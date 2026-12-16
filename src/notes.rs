use std::{
    fs,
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

/// The notes in `directory`, most recently modified first.
pub fn list(directory: &Path) -> Vec<PathBuf> {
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
    notes.into_iter().map(|(_, path)| path).collect()
}
