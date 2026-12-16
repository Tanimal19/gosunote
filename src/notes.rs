use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader, Read},
    path::{Path, PathBuf},
    time::SystemTime,
};

pub fn default_directory() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("gosunote"))
}

/// A path for a note created now. The file itself appears once something is written.
pub fn new_path(directory: &Path) -> PathBuf {
    let name = jiff::Zoned::now().strftime("%Y-%m-%d-%H%M%S").to_string();
    let mut path = directory.join(format!("{name}.md"));
    let mut suffix = 2;
    while path.exists() {
        path = directory.join(format!("{name}-{suffix}.md"));
        suffix += 1;
    }
    path
}

pub struct NoteEntry {
    pub path: PathBuf,
    pub title: String,
    modified: SystemTime,
}

impl NoteEntry {
    pub fn modified_label(&self) -> String {
        jiff::Zoned::try_from(self.modified)
            .map(|modified| modified.strftime("%m/%d %H:%M").to_string())
            .unwrap_or_default()
    }
}

/// The latest note in `directory`, or a path for a new one.
pub fn latest_or_new(directory: &Path) -> PathBuf {
    let latest = list(directory).into_iter().next();
    latest.map_or_else(|| new_path(directory), |note| note.path)
}

/// The notes in `directory`, most recently modified first.
pub fn list(directory: &Path) -> Vec<NoteEntry> {
    let mut notes: Vec<(SystemTime, PathBuf)> = fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
        .filter_map(|path| {
            let metadata = fs::metadata(&path).ok()?;
            let modified = metadata.modified().ok()?;
            metadata.is_file().then_some((modified, path))
        })
        .collect();
    notes.sort_by(|a, b| b.cmp(a));
    notes
        .into_iter()
        .map(|(modified, path)| NoteEntry {
            title: title(&path),
            path,
            modified,
        })
        .collect()
}

#[cfg(all(target_os = "macos", not(test)))]
pub fn move_to_trash(path: &Path) -> Result<(), String> {
    use objc2_foundation::{NSFileManager, NSURL};

    let url = NSURL::from_file_path(path).ok_or("invalid path")?;
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&url, None)
        .map_err(|error| error.localizedDescription().to_string())
}

#[cfg(all(not(target_os = "macos"), not(test)))]
pub fn move_to_trash(path: &Path) -> Result<(), String> {
    trash::delete(path).map_err(|error| error.to_string())
}

/// Keeps tests out of the real trash.
#[cfg(test)]
pub fn move_to_trash(path: &Path) -> Result<(), String> {
    fs::remove_file(path).map_err(|error| error.to_string())
}

/// The first line with text in it, or the file name if the note cannot be read.
fn title(path: &Path) -> String {
    const MAX_BYTES: u64 = 4096;
    let first_line = || -> io::Result<Option<String>> {
        for line in BufReader::new(File::open(path)?.take(MAX_BYTES)).split(b'\n') {
            let line = String::from_utf8_lossy(&line?).trim().to_owned();
            if !line.is_empty() {
                return Ok(Some(line));
            }
        }
        Ok(None)
    };
    match first_line() {
        Ok(Some(line)) => line,
        Ok(None) => "(Empty note)".to_owned(),
        Err(_) => path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into(),
    }
}
