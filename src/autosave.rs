use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use gpui::{App, AppContext, Context, Entity, SharedString, Task};

use crate::{
    input::{Edited, TextInput},
    notes::{self, NoteEntry},
};

const SAVE_INTERVAL: Duration = Duration::from_millis(500);

/// Loads one note at a time into a `TextInput` and writes it back at most every `SAVE_INTERVAL` while it
/// is being edited, and once more when switching notes or quitting.
pub struct Autosave {
    directory: PathBuf,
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
    /// Opens the latest note in `directory`, or a new one.
    pub fn start(directory: PathBuf, input: Entity<TextInput>, cx: &mut App) -> Entity<Self> {
        let path = notes::latest_or_new(&directory);
        let autosave = cx.new(|cx| {
            cx.subscribe(&input, |this: &mut Self, _, _: &Edited, cx| {
                if this.enabled {
                    this.unsaved = true;
                    this.schedule(cx);
                }
            })
            .detach();
            let mut this = Self {
                directory,
                input,
                file: NoteFile::new(path.clone()),
                enabled: true,
                unsaved: false,
                save_task: None,
                next_version: 1,
                error: None,
            };
            this.load(path, cx);
            this
        });
        // Holds the entity strongly: closing the window drops the note before the app quits.
        let on_quit = autosave.clone();
        cx.on_app_quit(move |cx| {
            on_quit.update(cx, |this, cx| this.save_now(cx));
            async {}
        })
        .detach();
        autosave
    }

    /// The notes on disk, including the latest edits to the current one.
    pub fn list(&mut self, cx: &mut Context<Self>) -> Vec<NoteEntry> {
        self.save_now(cx);
        notes::list(&self.directory)
    }

    /// Stays on the current note, with an error, if that cannot be saved first.
    pub fn open(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if path != self.file.path && self.save_now(cx) {
            self.load(path, cx);
        }
    }

    /// Moves a note to the system trash. If it was the current one, opens the latest of the rest.
    pub fn delete(&mut self, path: &Path, cx: &mut Context<Self>) {
        if let Err(error) = notes::move_to_trash(path) {
            self.error = Some(format!("Could not delete the note: {error}").into());
            cx.notify();
        } else if path == self.file.path {
            self.unsaved = false;
            self.save_task = None;
            self.load(notes::latest_or_new(&self.directory), cx);
        }
    }

    /// Like `open`, for a note without a file yet.
    pub fn open_new(&mut self, cx: &mut Context<Self>) {
        // Saving first creates the current file, so that the new path cannot collide with it.
        if self.save_now(cx) {
            self.load(notes::new_path(&self.directory), cx);
        }
    }

    fn load(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let (text, error) = match fs::read_to_string(&path) {
            Ok(text) => (text, None),
            Err(error) if error.kind() == io::ErrorKind::NotFound => (String::new(), None),
            Err(error) => {
                let message = format!(
                    "Could not read {}, so changes will not be saved: {error}",
                    path.display()
                );
                (String::new(), Some(message.into()))
            }
        };
        self.input.update(cx, |input, cx| input.set_text(&text, cx));
        self.file = NoteFile::new(path);
        self.enabled = error.is_none();
        self.error = error;
        cx.notify();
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
                        this.error = Some(format!("Could not save the note: {error}").into());
                    }
                }
                cx.notify();
            });
        }));
    }

    fn save_now(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.unsaved && self.save_task.is_none() {
            return true;
        }
        self.save_task = None;
        let (file, version, text) = self.next_write(cx);
        let result = file.write(version, &text);
        self.unsaved = result.is_err();
        if let Err(error) = result {
            eprintln!("failed to save {}: {error}", file.path.display());
            self.error = Some(format!("Could not save the note: {error}").into());
            cx.notify();
        }
        !self.unsaved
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
    fn new(path: PathBuf) -> Arc<Self> {
        Arc::new(Self {
            path,
            written_version: Mutex::new(0),
        })
    }

    /// Replaces the file in one step, so a crash leaves either the old note or the new one.
    /// Skips a background write that was overtaken by `save_now`, and empty notes that were never
    /// written.
    fn write(&self, version: u64, text: &str) -> io::Result<()> {
        let mut written_version = self.written_version.lock().unwrap();
        if version < *written_version || (text.is_empty() && !self.path.exists()) {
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
