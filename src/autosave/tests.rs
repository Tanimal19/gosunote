use gpui::{TestAppContext, VisualTestContext};
use tempfile::TempDir;

use super::*;
use crate::{Note, input};

fn open<'a>(
    directory: &Path,
    cx: &'a mut TestAppContext,
) -> (Entity<Note>, &'a mut VisualTestContext) {
    cx.update(input::bind_keys);
    cx.update(crate::bind_keys);
    let directory = directory.to_owned();
    cx.add_window_view(|window, cx| Note::new(directory, window, cx))
}

/// A notes directory that does not exist yet.
fn notes_directory(parent: &TempDir) -> PathBuf {
    parent.path().join("gosunote")
}

/// The contents of every note, latest first.
fn saved(directory: &Path) -> Vec<String> {
    notes::list(directory)
        .iter()
        .map(|path| fs::read_to_string(path).unwrap())
        .collect()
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
    let parent = tempfile::tempdir().unwrap();
    let directory = notes_directory(&parent);
    let (_, window) = open(&directory, cx);
    window.simulate_input("中文");
    wait(window, 400);
    assert_eq!(saved(&directory), [""; 0]);
    // Typing on does not postpone the save.
    window.simulate_keystrokes("enter");
    wait(window, 100);
    assert_eq!(saved(&directory), ["中文\n"]);
    window.simulate_input("b");
    wait(window, 500);
    assert_eq!(saved(&directory), ["中文\nb"]);
    window.simulate_keystrokes(shortcut!("z"));
    wait(window, 500);
    assert_eq!(saved(&directory), ["中文\n"]);
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
    close_window(window);

    let (note, window) = open(&directory, cx);
    assert_eq!(text(&note, window), "中文\n");
    window.simulate_input("c");
    assert_eq!(text(&note, window), "中文\nc");
}

#[gpui::test]
fn quitting_right_after_an_edit_saves_it(cx: &mut TestAppContext) {
    let parent = tempfile::tempdir().unwrap();
    let directory = notes_directory(&parent);
    let (note, window) = open(&directory, cx);
    window.simulate_input("last words");
    drop(note);
    close_window(window);
    assert_eq!(saved(&directory), [""; 0]);
    cx.quit();
    assert_eq!(saved(&directory), ["last words"]);
}

#[gpui::test]
fn viewing_a_note_never_writes_it(cx: &mut TestAppContext) {
    let parent = tempfile::tempdir().unwrap();
    let directory = parent.path();
    let path = directory.join("note.md");
    fs::write(&path, "a\r\nb").unwrap();
    let (note, window) = open(directory, cx);
    assert_eq!(text(&note, window), "a\nb");
    window.simulate_keystrokes("up left right");
    wait(window, 1000);
    cx.quit();
    assert_eq!(fs::read_to_string(&path).unwrap(), "a\r\nb");
}

#[gpui::test]
fn an_unreadable_note_is_reported_and_kept(cx: &mut TestAppContext) {
    let parent = tempfile::tempdir().unwrap();
    let directory = parent.path();
    let path = directory.join("note.md");
    fs::write(&path, b"\xff\xfe broken").unwrap();
    let (note, window) = open(directory, cx);
    assert!(error(&note, window).is_some());
    window.simulate_input("x");
    wait(window, 1000);
    cx.quit();
    assert_eq!(fs::read(&path).unwrap(), b"\xff\xfe broken");
}

#[gpui::test]
fn a_failed_save_is_reported_and_retried(cx: &mut TestAppContext) {
    let parent = tempfile::tempdir().unwrap();
    let directory = notes_directory(&parent);
    let (note, window) = open(&directory, cx);
    // A file where the note's directory should be makes every write fail.
    let blocker = &directory;
    fs::write(blocker, "").unwrap();
    window.simulate_input("a");
    wait(window, 500);
    assert!(error(&note, window).is_some());

    fs::remove_file(blocker).unwrap();
    window.simulate_input("b");
    wait(window, 500);
    assert_eq!(error(&note, window), None);
    assert_eq!(saved(&directory), ["ab"]);
}

#[test]
fn an_overtaken_write_is_skipped() {
    let parent = tempfile::tempdir().unwrap();
    let file = NoteFile::new(parent.path().join("note.md"));
    file.write(2, "new").unwrap();
    file.write(1, "old").unwrap();
    assert_eq!(fs::read_to_string(&file.path).unwrap(), "new");
}

#[gpui::test]
fn a_new_note_keeps_the_old_one_and_the_latest_opens_at_startup(cx: &mut TestAppContext) {
    let parent = tempfile::tempdir().unwrap();
    let directory = notes_directory(&parent);
    let (note, window) = open(&directory, cx);
    window.simulate_input("first");
    window.simulate_keystrokes(shortcut!("n"));
    // Switching saves at once, and the new note has no file or undo history yet.
    assert_eq!(saved(&directory), ["first"]);
    window.simulate_keystrokes(shortcut!("z"));
    assert_eq!(text(&note, window), "");
    window.simulate_keystrokes(shortcut!("n"));
    window.simulate_keystrokes(shortcut!("n"));
    window.simulate_input("second");
    wait(window, 500);
    assert_eq!(saved(&directory), ["second", "first"]);
    close_window(window);

    let (note, window) = open(&directory, cx);
    assert_eq!(text(&note, window), "second");
}

#[gpui::test]
fn a_note_that_cannot_be_saved_stays_open(cx: &mut TestAppContext) {
    let parent = tempfile::tempdir().unwrap();
    let directory = notes_directory(&parent);
    let (note, window) = open(&directory, cx);
    fs::write(&directory, "").unwrap();
    window.simulate_input("keep me");
    window.simulate_keystrokes(shortcut!("n"));
    assert_eq!(text(&note, window), "keep me");
    assert!(error(&note, window).is_some());
}
