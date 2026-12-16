use gpui::{TestAppContext, VisualTestContext};
use tempfile::TempDir;

use super::*;
use crate::{Note, input};

fn open<'a>(path: &Path, cx: &'a mut TestAppContext) -> (Entity<Note>, &'a mut VisualTestContext) {
    cx.update(input::bind_keys);
    let path = path.to_owned();
    cx.add_window_view(|window, cx| Note::new(path, window, cx))
}

fn note_path(directory: &TempDir) -> PathBuf {
    directory.path().join("gosunote").join("note.md")
}

fn text(note: &Entity<Note>, cx: &mut VisualTestContext) -> String {
    note.read_with(cx, |note, cx| note.input.read(cx).text().to_string())
}

fn error(note: &Entity<Note>, cx: &mut VisualTestContext) -> Option<SharedString> {
    note.read_with(cx, |note, cx| note.autosave.read(cx).error())
}

fn wait(cx: &mut VisualTestContext, milliseconds: u64) {
    cx.executor()
        .advance_clock(Duration::from_millis(milliseconds));
    cx.run_until_parked();
}

fn close_window(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.remove_window());
    cx.run_until_parked();
}

#[gpui::test]
fn edits_are_saved_while_typing_and_loaded_again(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let path = note_path(&directory);
    let (_, window) = open(&path, cx);
    window.simulate_input("中文");
    wait(window, 400);
    assert!(!path.exists());
    // Typing on does not postpone the save.
    window.simulate_keystrokes("enter");
    wait(window, 100);
    assert_eq!(fs::read_to_string(&path).unwrap(), "中文\n");
    window.simulate_input("b");
    wait(window, 500);
    assert_eq!(fs::read_to_string(&path).unwrap(), "中文\nb");
    window.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-z"
    } else {
        "ctrl-z"
    });
    wait(window, 500);
    assert_eq!(fs::read_to_string(&path).unwrap(), "中文\n");
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    close_window(window);

    let (note, window) = open(&path, cx);
    assert_eq!(text(&note, window), "中文\n");
    window.simulate_input("c");
    assert_eq!(text(&note, window), "中文\nc");
}

#[gpui::test]
fn quitting_right_after_an_edit_saves_it(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let path = note_path(&directory);
    let (note, window) = open(&path, cx);
    window.simulate_input("last words");
    drop(note);
    close_window(window);
    assert!(!path.exists());
    cx.quit();
    assert_eq!(fs::read_to_string(&path).unwrap(), "last words");
}

#[gpui::test]
fn viewing_a_note_never_writes_it(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("note.md");
    fs::write(&path, "a\r\nb").unwrap();
    let (note, window) = open(&path, cx);
    assert_eq!(text(&note, window), "a\nb");
    window.simulate_keystrokes("up left right");
    wait(window, 1000);
    cx.quit();
    assert_eq!(fs::read_to_string(&path).unwrap(), "a\r\nb");
}

#[gpui::test]
fn an_unreadable_note_is_reported_and_kept(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("note.md");
    fs::write(&path, b"\xff\xfe broken").unwrap();
    let (note, window) = open(&path, cx);
    assert!(error(&note, window).is_some());
    window.simulate_input("x");
    wait(window, 1000);
    cx.quit();
    assert_eq!(fs::read(&path).unwrap(), b"\xff\xfe broken");
}

#[gpui::test]
fn a_failed_save_is_reported_and_retried(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let path = note_path(&directory);
    let (note, window) = open(&path, cx);
    // A file where the note's directory should be makes every write fail.
    let blocker = path.parent().unwrap();
    fs::write(blocker, "").unwrap();
    window.simulate_input("a");
    wait(window, 500);
    assert!(error(&note, window).is_some());

    fs::remove_file(blocker).unwrap();
    window.simulate_input("b");
    wait(window, 500);
    assert_eq!(error(&note, window), None);
    assert_eq!(fs::read_to_string(&path).unwrap(), "ab");
}

#[test]
fn an_overtaken_write_is_skipped() {
    let directory = tempfile::tempdir().unwrap();
    let file = NoteFile {
        path: note_path(&directory),
        written_version: Mutex::new(0),
    };
    file.write(2, "new").unwrap();
    file.write(1, "old").unwrap();
    assert_eq!(fs::read_to_string(&file.path).unwrap(), "new");
}
