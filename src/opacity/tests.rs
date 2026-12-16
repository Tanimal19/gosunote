use gpui::{Entity, TestAppContext, VisualTestContext};

use super::*;
use crate::Note;

fn open<'a>(
    directory: &Path,
    cx: &'a mut TestAppContext,
) -> (Entity<Note>, &'a mut VisualTestContext) {
    cx.update(crate::bind_keys);
    let directory = directory.to_owned();
    cx.add_window_view(|window, cx| Note::new(directory, window, cx))
}

fn press(key: &str, times: usize, cx: &mut VisualTestContext) {
    let modifier = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    for _ in 0..times {
        cx.simulate_keystrokes(&format!("{modifier}-shift-{key}"));
    }
}

fn opacity(note: &Entity<Note>, cx: &mut VisualTestContext) -> u8 {
    note.read_with(cx, |note, _| note.opacity.0)
}

#[gpui::test]
fn shortcuts_adjust_the_opacity_and_it_is_kept(cx: &mut TestAppContext) {
    let parent = tempfile::tempdir().unwrap();
    let directory = parent.path().join("gosunote");
    let (note, window) = open(&directory, cx);
    assert_eq!(opacity(&note, window), 50);
    press("up", 2, window);
    assert_eq!(opacity(&note, window), 70);
    press("down", 1, window);
    assert_eq!(opacity(&note, window), 60);

    let (note, window) = open(&directory, cx);
    assert_eq!(opacity(&note, window), 60);
}

#[gpui::test]
fn opacity_stops_at_its_limits(cx: &mut TestAppContext) {
    let parent = tempfile::tempdir().unwrap();
    let (note, window) = open(parent.path(), cx);
    press("up", 10, window);
    assert_eq!(opacity(&note, window), 100);
    press("down", 12, window);
    assert_eq!(opacity(&note, window), 10);
}

#[gpui::test]
fn shortcuts_do_nothing_on_the_solid_background(cx: &mut TestAppContext) {
    let parent = tempfile::tempdir().unwrap();
    let (note, window) = open(parent.path(), cx);
    note.update_in(window, |note, window, cx| {
        note.toggle_transparent(window, cx)
    });
    press("up", 1, window);
    assert_eq!(opacity(&note, window), 50);
}

#[gpui::test]
fn an_invalid_file_falls_back_to_the_default(cx: &mut TestAppContext) {
    let parent = tempfile::tempdir().unwrap();
    for text in ["", "abc", "0", "250", "-10"] {
        fs::write(parent.path().join(FILE_NAME), text).unwrap();
        let (note, window) = open(parent.path(), cx);
        assert_eq!(opacity(&note, window), 50, "{text:?}");
    }
}
