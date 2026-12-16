use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use gpui::{App, AppContext, Context, Entity, SharedString, Task};

use crate::input::{Edited, TextInput};

const SAVE_INTERVAL: Duration = Duration::from_millis(500);

pub fn default_path() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("gosunote").join("note.md"))
}

/// Loads the note into a `TextInput` and writes it back at most every `SAVE_INTERVAL` while it
/// is being edited, and once more when the app quits.
pub struct Autosave {
    input: Entity<TextInput>,
    file: Arc<NoteFile>,
    /// Off when the existing note could not be read, so that it is never overwritten.
    enabled: bool,
    unsaved: bool,
    save_task: Option<Task<()>>,
    next_version: u64,
    error: Option<SharedString>,
}

impl Autosave {
    pub fn start(path: PathBuf, input: Entity<TextInput>, cx: &mut App) -> Entity<Self> {
        let error = match fs::read_to_string(&path) {
            Ok(text) => {
                input.update(cx, |input, cx| input.set_text(&text, cx));
                None
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => {
                Some(format!("無法讀取 {}，這次的內容不會儲存：{error}", path.display()).into())
            }
        };
        let autosave = cx.new(|cx| {
            cx.subscribe(&input, |this: &mut Self, _, _: &Edited, cx| {
                if this.enabled {
                    this.unsaved = true;
                    this.schedule(cx);
                }
            })
            .detach();
            Self {
                input,
                file: Arc::new(NoteFile {
                    path,
                    written_version: Mutex::new(0),
                }),
                enabled: error.is_none(),
                unsaved: false,
                save_task: None,
                next_version: 1,
                error,
            }
        });
        // Holds the entity strongly: closing the window drops the note before the app quits.
        let on_quit = autosave.clone();
        cx.on_app_quit(move |cx| {
            on_quit.update(cx, |this, cx| this.save_before_quit(cx));
            async {}
        })
        .detach();
        autosave
    }

    pub fn error(&self) -> Option<SharedString> {
        self.error.clone()
    }

    fn schedule(&mut self, cx: &mut Context<Self>) {
        if self.save_task.is_some() {
            return;
        }
        self.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_INTERVAL).await;
            let Ok(save) = this.update(cx, |this, cx| {
                this.unsaved = false;
                let (file, version, text) = this.next_write(cx);
                cx.background_spawn(async move { file.write(version, &text) })
            }) else {
                return;
            };
            let result = save.await;
            let _ = this.update(cx, |this, cx| {
                this.save_task = None;
                match result {
                    Ok(()) => {
                        this.error = None;
                        if this.unsaved {
                            this.schedule(cx);
                        }
                    }
                    Err(error) => {
                        // Retried on the next edit, or when quitting.
                        this.unsaved = true;
                        this.error = Some(format!("儲存失敗：{error}").into());
                    }
                }
                cx.notify();
            });
        }));
    }

    fn save_before_quit(&mut self, cx: &mut Context<Self>) {
        if self.unsaved || self.save_task.is_some() {
            let (file, version, text) = self.next_write(cx);
            if let Err(error) = file.write(version, &text) {
                eprintln!("failed to save {}: {error}", file.path.display());
            }
        }
    }

    fn next_write(&mut self, cx: &App) -> (Arc<NoteFile>, u64, SharedString) {
        let version = self.next_version;
        self.next_version += 1;
        (self.file.clone(), version, self.input.read(cx).text())
    }
}

struct NoteFile {
    path: PathBuf,
    written_version: Mutex<u64>,
}

impl NoteFile {
    /// Replaces the file in one step, so a crash leaves either the old note or the new one.
    /// Skips a background write that was overtaken by the one made when quitting.
    fn write(&self, version: u64, text: &str) -> io::Result<()> {
        let mut written_version = self.written_version.lock().unwrap();
        if version < *written_version {
            return Ok(());
        }
        let directory = self.path.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(directory)?;
        let temporary = self.path.with_extension("md.tmp");
        let mut file = File::create(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, &self.path)?;
        *written_version = version;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
