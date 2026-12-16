use std::{
    fs,
    path::Path,
    time::{Duration, SystemTime},
};

use gpui::{Modifiers, TestAppContext, VisualTestContext, point};

use super::*;
use crate::Note;

/// Writes `notes` so that the first is the latest, and opens the app on them.
fn open<'a>(
    directory: &Path,
    notes: &[&str],
    cx: &'a mut TestAppContext,
) -> (Entity<Note>, &'a mut VisualTestContext) {
    for (index, text) in notes.iter().enumerate() {
        let path = directory.join(format!("{index}.md"));
        fs::write(&path, text).unwrap();
        let age = Duration::from_secs(60 * (index as u64 + 1));
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(SystemTime::now() - age).unwrap();
    }
    cx.update(crate::bind_keys);
    let directory = directory.to_owned();
    cx.add_window_view(|window, cx| Note::new(directory, window, cx))
}

/// The titles on screen with `>` before the selected one, or `None` when the list is closed.
fn listed(note: &Entity<Note>, cx: &mut VisualTestContext) -> Option<Vec<String>> {
    cx.run_until_parked();
    note.read_with(cx, |note, cx| {
        let list = note.list.as_ref()?.read(cx);
        let mark = |index| if index == list.selected { ">" } else { "" };
        let titles = list.matches(cx).into_iter().enumerate();
        Some(
            titles
                .map(|(index, entry)| format!("{}{}", mark(index), entry.title))
                .collect(),
        )
    })
}

fn text(note: &Entity<Note>, cx: &mut VisualTestContext) -> String {
    note.read_with(cx, |note, cx| note.input.read(cx).text().to_string())
}

#[gpui::test]
fn picking_a_note_with_the_keyboard(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let notes = ["\n  apple\nred", "banana", "", "蘋果派"];
    let (note, cx) = open(directory.path(), &notes, cx);
    cx.simulate_input("x");
    cx.simulate_keystrokes(shortcut!("p"));
    let all = ["apple", "banana", "(Empty note)", "蘋果派"];
    let all: Vec<_> = all.iter().map(|title| title.to_string()).collect();
    let mut selected_first = all.clone();
    // The pending "x" was typed at the end, so the title is unchanged.
    selected_first[0].insert(0, '>');
    assert_eq!(listed(&note, cx), Some(selected_first));

    cx.simulate_keystrokes("down down down down up");
    assert_eq!(listed(&note, cx).unwrap()[2], ">(Empty note)");
    cx.simulate_input("AN");
    assert_eq!(listed(&note, cx).unwrap(), [">banana"]);
    cx.simulate_keystrokes("enter");
    assert_eq!(listed(&note, cx), None);
    assert_eq!(text(&note, cx), "banana");

    // The editor has the focus back, and the edited note moves to the top.
    cx.simulate_input("!");
    cx.simulate_keystrokes(shortcut!("p"));
    assert_eq!(listed(&note, cx).unwrap()[..2], [">banana!", "apple"]);
    cx.simulate_input("zzz");
    assert_eq!(listed(&note, cx).unwrap(), [""; 0]);
    cx.simulate_keystrokes("down enter escape");
    assert_eq!(listed(&note, cx), None);
    assert_eq!(text(&note, cx), "banana!");
    let first = fs::read_to_string(directory.path().join("0.md")).unwrap();
    assert_eq!(first, "\n  apple\nredx");
}

#[gpui::test]
fn using_the_list_with_the_mouse(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let (note, cx) = open(directory.path(), &["one", "two"], cx);
    let width = cx.update(|window, _| window.viewport_size().width);
    let button = point(width - px(16.), crate::TITLEBAR_HEIGHT / 2.);
    cx.simulate_click(button, Modifiers::default());
    assert_eq!(listed(&note, cx).unwrap(), [">one", "two"]);
    cx.simulate_click(button, Modifiers::default());
    assert_eq!(listed(&note, cx), None);

    cx.simulate_click(button, Modifiers::default());
    cx.run_until_parked();
    let row = note.read_with(cx, |note, cx| {
        let list = note.list.as_ref().unwrap().read(cx);
        list.scroll.bounds_for_item(1).unwrap()
    });
    cx.simulate_click(row.center(), Modifiers::default());
    assert_eq!(listed(&note, cx), None);
    assert_eq!(text(&note, cx), "two");
}

#[gpui::test]
fn the_selection_scrolls_into_view(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let titles: Vec<_> = (0..200).map(|index| format!("note {index}")).collect();
    let titles: Vec<_> = titles.iter().map(String::as_str).collect();
    let (note, cx) = open(directory.path(), &titles, cx);
    cx.simulate_keystrokes(shortcut!("p"));
    for _ in 0..199 {
        cx.simulate_keystrokes("down");
    }
    cx.run_until_parked();
    note.read_with(cx, |note, cx| {
        let list = note.list.as_ref().unwrap().read(cx);
        let row = list.scroll.bounds_for_item(199).unwrap() + list.scroll.offset();
        assert!(row.bottom() <= list.scroll.bounds().bottom() + px(1.));
        assert!(row.top() >= list.scroll.bounds().top());
    });
}

#[gpui::test]
fn a_new_note_closes_the_list(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let (note, cx) = open(directory.path(), &["one"], cx);
    cx.simulate_keystrokes(shortcut!("p"));
    cx.simulate_keystrokes(shortcut!("n"));
    assert_eq!(listed(&note, cx), None);
    cx.simulate_input("fresh");
    cx.simulate_keystrokes(shortcut!("p"));
    assert_eq!(listed(&note, cx).unwrap(), [">fresh", "one"]);
}

#[gpui::test]
fn deleting_notes(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let (note, cx) = open(directory.path(), &["one", "two", "three"], cx);
    cx.simulate_input("!");
    cx.simulate_keystrokes(shortcut!("p"));
    cx.simulate_keystrokes("down down");
    cx.simulate_keystrokes(shortcut!("backspace"));
    assert_eq!(listed(&note, cx).unwrap(), ["one!", ">two"]);
    assert_eq!(text(&note, cx), "one!");

    // Deleting the open note shows the next one, and autosave does not bring it back.
    cx.simulate_keystrokes("up");
    cx.simulate_keystrokes(shortcut!("backspace"));
    assert_eq!(listed(&note, cx).unwrap(), [">two"]);
    assert_eq!(text(&note, cx), "two");
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert!(!directory.path().join("0.md").exists());

    cx.simulate_keystrokes(shortcut!("backspace"));
    cx.simulate_keystrokes(shortcut!("backspace"));
    assert_eq!(listed(&note, cx).unwrap(), [""; 0]);
    cx.simulate_keystrokes("escape");
    assert_eq!(text(&note, cx), "");
    cx.simulate_input("again");
    cx.simulate_keystrokes(shortcut!("p"));
    assert_eq!(listed(&note, cx).unwrap(), [">again"]);
}
