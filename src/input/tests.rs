use gpui::{Modifiers, ScrollDelta, TestAppContext, VisualTestContext, point};

use super::*;

// The test text system gives every char a fixed advance of 0.6em, 9.6px at 16px.
const CHAR: f32 = 9.6;
const LINE: f32 = 24.;

struct Host {
    input: Entity<TextInput>,
    chars_per_row: f32,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(self.chars_per_row * CHAR + 1. + 2. * 12.))
            .h(px(10. * LINE))
            .child(self.input.clone())
    }
}

fn open(
    cx: &mut TestAppContext,
    chars_per_row: f32,
) -> (Entity<TextInput>, &mut VisualTestContext) {
    cx.update(bind_keys);
    let (host, cx) = cx.add_window_view(|window, cx| {
        let input = cx.new(|cx| TextInput::new("", cx));
        window.focus(&input.focus_handle(cx), cx);
        Host {
            input,
            chars_per_row,
        }
    });
    (host.read_with(cx, |host, _| host.input.clone()), cx)
}

/// The text with `|` at the caret, and the caret's (column, row) on screen.
#[track_caller]
fn check(
    input: &Entity<TextInput>,
    cx: &mut VisualTestContext,
    text: &str,
    (column, row): (usize, usize),
) {
    cx.run_until_parked();
    input.read_with(cx, |input, _| {
        let mut actual = input.content.to_string();
        actual.insert(input.cursor_offset(), '|');
        assert_eq!(actual, text);
        let position = input
            .current_layout()
            .unwrap()
            .caret_position(input.caret());
        let actual = (
            (position.x / px(CHAR)).round() as usize,
            (position.y / px(LINE)).round() as usize,
        );
        assert_eq!(actual, (column, row), "caret at {text:?}");
    });
}

#[gpui::test]
fn enter_splits_and_backspace_or_delete_joins(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 20.);
    cx.simulate_input("ab");
    cx.simulate_keystrokes("left enter");
    check(&input, cx, "a\n|b", (0, 1));
    cx.simulate_keystrokes("enter");
    check(&input, cx, "a\n\n|b", (0, 2));
    cx.simulate_keystrokes("backspace backspace");
    check(&input, cx, "a|b", (1, 0));
    cx.simulate_keystrokes("enter left delete");
    check(&input, cx, "a|b", (1, 0));
    cx.simulate_keystrokes("end enter");
    check(&input, cx, "ab\n|", (0, 1));
}

#[gpui::test]
fn up_and_down_keep_the_column(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 20.);
    cx.simulate_input("abcd");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("x");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("efgh");
    cx.simulate_keystrokes("left up");
    check(&input, cx, "abcd\nx|\nefgh", (1, 1));
    cx.simulate_keystrokes("up");
    check(&input, cx, "abc|d\nx\nefgh", (3, 0));
    cx.simulate_keystrokes("up");
    check(&input, cx, "|abcd\nx\nefgh", (0, 0));
    cx.simulate_keystrokes("down down");
    check(&input, cx, "abcd\nx\n|efgh", (0, 2));
    cx.simulate_keystrokes("down");
    check(&input, cx, "abcd\nx\nefgh|", (4, 2));
}

#[gpui::test]
fn caret_moves_by_wrapped_row(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 4.);
    cx.simulate_input("abcdefghij");
    check(&input, cx, "abcdefghij|", (2, 2));
    cx.simulate_keystrokes("home");
    check(&input, cx, "abcdefgh|ij", (0, 2));
    cx.simulate_keystrokes("up");
    check(&input, cx, "abcd|efghij", (0, 1));
    cx.simulate_keystrokes("end");
    check(&input, cx, "abcdefgh|ij", (4, 1));
    cx.simulate_keystrokes("up");
    check(&input, cx, "abcd|efghij", (4, 0));
    cx.simulate_keystrokes("down home");
    check(&input, cx, "abcd|efghij", (0, 1));
}

#[gpui::test]
fn cjk_and_emoji_move_by_grapheme(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 20.);
    cx.simulate_input("中文");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("字");
    cx.simulate_keystrokes("up");
    check(&input, cx, "中|文\n字", (1, 0));
    input.update_in(cx, |input, window, cx| {
        input.replace_text_in_range(None, "👩‍💻", window, cx)
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("left");
    check(&input, cx, "中|👩‍💻文\n字", (1, 0));
    cx.simulate_keystrokes("right backspace");
    check(&input, cx, "中|文\n字", (1, 0));
}

#[gpui::test]
fn empty_note_accepts_every_key(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 4.);
    cx.simulate_keystrokes("up down left right home end backspace delete");
    check(&input, cx, "|", (0, 0));
}

/// A window position in the middle of a row, `columns` chars from the text's left edge.
fn at(
    input: &Entity<TextInput>,
    cx: &mut VisualTestContext,
    columns: f32,
    row: f32,
) -> Point<Pixels> {
    let origin = input.read_with(cx, |input, _| input.last_bounds.unwrap().origin);
    origin + point(px(columns * CHAR), px((row + 0.5) * LINE))
}

#[track_caller]
fn check_selected(input: &Entity<TextInput>, cx: &mut VisualTestContext, expected: &str) {
    input.read_with(cx, |input, _| {
        assert_eq!(&input.content[input.selected_range.clone()], expected);
    });
}

#[gpui::test]
fn click_picks_the_nearest_gap(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 4.);
    cx.simulate_input("abcdef");
    cx.run_until_parked();
    for (columns, row, text, position) in [
        (1.2, 0., "a|bcdef", (1, 0)),
        (3.2, 0., "abc|def", (3, 0)),
        (3.8, 0., "abcd|ef", (4, 0)),
        (1.2, 1., "abcde|f", (1, 1)),
        (1.8, 1., "abcdef|", (2, 1)),
        (-0.5, 1., "abcd|ef", (0, 1)),
        (0.2, 6., "abcdef|", (2, 1)),
    ] {
        let target = at(&input, cx, columns, row);
        cx.simulate_click(target, Modifiers::default());
        check(&input, cx, text, position);
    }
}

#[gpui::test]
fn drag_selects_across_rows_and_past_the_note(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 4.);
    cx.simulate_input("abcdef");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("gh");
    cx.run_until_parked();
    let none = Modifiers::default();

    let start = at(&input, cx, 2., 0.);
    cx.simulate_mouse_down(start, MouseButton::Left, none);
    let target = at(&input, cx, 1., 2.);
    cx.simulate_mouse_move(target, MouseButton::Left, none);
    check_selected(&input, cx, "cdef\ng");
    let target = at(&input, cx, 30., 1.);
    cx.simulate_mouse_move(target, MouseButton::Left, none);
    check_selected(&input, cx, "cdef");
    let target = at(&input, cx, 1., -5.);
    cx.simulate_mouse_move(target, MouseButton::Left, none);
    check_selected(&input, cx, "ab");
    cx.simulate_mouse_up(target, MouseButton::Left, none);
    let target = at(&input, cx, 1., 2.);
    cx.simulate_mouse_move(target, None, none);
    check_selected(&input, cx, "ab");

    cx.simulate_click(start, none);
    let target = at(&input, cx, 1., 1.);
    cx.simulate_click(target, Modifiers::shift());
    check_selected(&input, cx, "cde");
}

#[gpui::test]
fn shift_up_and_down_extend_by_row(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 4.);
    cx.simulate_input("abcdefghij");
    cx.simulate_keystrokes("up up");
    check(&input, cx, "ab|cdefghij", (2, 0));
    cx.simulate_keystrokes("shift-down");
    check_selected(&input, cx, "cdef");
    cx.simulate_keystrokes("shift-down shift-down");
    check_selected(&input, cx, "cdefghij");
    cx.simulate_keystrokes("home end");
    cx.simulate_keystrokes("up end shift-up");
    check_selected(&input, cx, "efgh");
    cx.simulate_keystrokes("shift-up");
    check_selected(&input, cx, "abcdefgh");
}

#[gpui::test]
fn composing_replaces_the_selection_and_can_be_cancelled(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 4.);
    cx.simulate_input("abcdef");
    cx.simulate_keystrokes("left shift-up");
    check_selected(&input, cx, "bcde");
    for (marked, text, position) in [
        ("ㄓ", "aㄓ|f", (2, 0)),
        ("ㄓㄨ", "aㄓㄨ|f", (3, 0)),
        ("", "a|f", (1, 0)),
    ] {
        input.update_in(cx, |input, window, cx| {
            input.replace_and_mark_text_in_range(None, marked, None, window, cx)
        });
        check(&input, cx, text, position);
    }
    cx.simulate_input("x");
    check(&input, cx, "ax|f", (2, 0));
}

#[gpui::test]
fn existing_selection_and_ime_work_across_rows(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 4.);
    cx.simulate_input("abcdef");
    cx.simulate_keystrokes("enter");
    input.update_in(cx, |input, window, cx| {
        input.replace_and_mark_text_in_range(None, "ㄓ", None, window, cx)
    });
    cx.run_until_parked();
    input.update_in(cx, |input, window, cx| {
        let origin = input.last_bounds.unwrap();
        let bounds = input.bounds_for_range(7..8, origin, window, cx).unwrap();
        assert_eq!(bounds.origin, origin.origin + point(px(0.), px(2. * LINE)));
        input.replace_text_in_range(None, "中", window, cx);
    });
    check(&input, cx, "abcdef\n中|", (1, 2));

    let target = at(&input, cx, 1., 1.);
    cx.simulate_click(target, Modifiers::default());
    check(&input, cx, "abcde|f\n中", (1, 1));
    cx.simulate_keystrokes("shift-right shift-right");
    cx.simulate_keystrokes("backspace");
    check(&input, cx, "abcde|中", (1, 1));
}

#[gpui::test]
fn clicking_blank_space_in_the_note_moves_the_caret(cx: &mut TestAppContext) {
    cx.update(bind_keys);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().to_owned();
    let (note, cx) = cx.add_window_view(|window, cx| crate::Note::new(path, window, cx));
    let input = note.read_with(cx, |note, _| note.input.clone());
    cx.simulate_input("ab");
    cx.simulate_keystrokes("home");
    let window_size = cx.update(|window, _| window.viewport_size());
    let bottom = point(window_size.width / 2., window_size.height - px(5.));
    cx.simulate_click(bottom, Modifiers::default());
    check(&input, cx, "ab|", (2, 0));
    let top_left = point(px(3.), crate::TITLEBAR_HEIGHT + px(2.));
    cx.simulate_click(top_left, Modifiers::default());
    check(&input, cx, "|ab", (0, 0));
}

#[cfg(target_os = "macos")]
const REDO: &str = "cmd-shift-z";
#[cfg(not(target_os = "macos"))]
const REDO: &str = "ctrl-y";

/// Presses `key` with the platform's main modifier, e.g. `z` as `cmd-z`.
fn press(cx: &mut VisualTestContext, key: &str) {
    let modifier = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    cx.simulate_keystrokes(&format!("{modifier}-{key}"));
}

#[gpui::test]
fn undo_and_redo_step_by_word_newline_and_deletion(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 20.);
    cx.simulate_input("one two");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("abc");
    cx.simulate_keystrokes("backspace backspace");
    let steps = [
        ("one two\na|", (1, 1)),
        ("one two\nabc|", (3, 1)),
        ("one two\n|", (0, 1)),
        ("one two|", (7, 0)),
        ("one |", (4, 0)),
        ("|", (0, 0)),
    ];
    for (text, position) in steps {
        check(&input, cx, text, position);
        press(cx, "z");
    }
    check(&input, cx, "|", (0, 0));
    for (text, position) in steps.into_iter().rev() {
        check(&input, cx, text, position);
        cx.simulate_keystrokes(REDO);
    }

    press(cx, "z");
    cx.simulate_input("X");
    cx.simulate_keystrokes(REDO);
    check(&input, cx, "one two\nabcX|", (4, 1));
}

#[gpui::test]
fn moving_the_caret_splits_undo_and_selection_is_restored(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 20.);
    cx.simulate_input("ab");
    cx.simulate_keystrokes("left right");
    cx.simulate_input("cd");
    cx.simulate_keystrokes("shift-left shift-left");
    cx.simulate_input("X");
    check(&input, cx, "abX|", (3, 0));
    press(cx, "z");
    check_selected(&input, cx, "cd");
    press(cx, "z");
    check(&input, cx, "ab|", (2, 0));
}

#[gpui::test]
fn a_composition_is_one_undo_step(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 20.);
    let compose = |cx: &mut VisualTestContext, marked: &[&str], committed: Option<&str>| {
        input.update_in(cx, |input, window, cx| {
            for text in marked {
                input.replace_and_mark_text_in_range(None, text, None, window, cx);
            }
            if let Some(text) = committed {
                input.replace_text_in_range(None, text, window, cx);
            }
        });
    };
    compose(cx, &["ㄓ", "ㄓㄨ"], Some("中"));
    compose(cx, &["ㄨ", "ㄨㄣ"], Some("文"));
    compose(cx, &["ㄅ", ""], None);
    check(&input, cx, "中文|", (2, 0));
    press(cx, "z");
    check(&input, cx, "中|", (1, 0));
    press(cx, "z");
    check(&input, cx, "|", (0, 0));
    cx.simulate_keystrokes(REDO);
    cx.simulate_keystrokes(REDO);
    check(&input, cx, "中文|", (2, 0));
}

#[gpui::test]
fn clipboard_keeps_line_breaks(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 20.);
    cx.write_to_clipboard(ClipboardItem::new_string("a\r\nb\rc\nd".into()));
    press(cx, "v");
    check(&input, cx, "a\nb\nc\nd|", (1, 3));
    press(cx, "a");
    press(cx, "x");
    check(&input, cx, "|", (0, 0));
    press(cx, "v");
    press(cx, "v");
    check(&input, cx, "a\nb\nc\nda\nb\nc\nd|", (1, 6));
    press(cx, "z");
    check(&input, cx, "a\nb\nc\nd|", (1, 3));
}

/// The caret's row within the visible area.
fn visible_row(input: &Entity<TextInput>, cx: &mut VisualTestContext) -> f32 {
    cx.run_until_parked();
    input.read_with(cx, |input, _| {
        let position = input
            .current_layout()
            .unwrap()
            .caret_position(input.caret());
        (position.y - input.scroll_top) / px(LINE)
    })
}

#[gpui::test]
fn long_notes_scroll_with_the_caret_and_the_wheel(cx: &mut TestAppContext) {
    // The host shows 10 rows.
    let (input, cx) = open(cx, 4.);
    for _ in 0..19 {
        cx.simulate_input("x");
        cx.simulate_keystrokes("enter");
    }
    assert_eq!(visible_row(&input, cx), 9.);

    let scroll = |cx: &mut VisualTestContext, lines: f32| {
        cx.simulate_event(ScrollEvent {
            position: point(px(20.), px(20.)),
            delta: ScrollDelta::Lines(point(0., lines)),
            ..Default::default()
        });
    };
    scroll(cx, 4.);
    assert_eq!(visible_row(&input, cx), 13.);
    scroll(cx, 100.);
    assert_eq!(visible_row(&input, cx), 19.);
    scroll(cx, -1.);
    assert_eq!(visible_row(&input, cx), 18.);

    // Clicks land on the scrolled rows, and typing brings the caret back.
    let target = at(&input, cx, 0., 3.);
    cx.simulate_click(target, Modifiers::default());
    assert_eq!(visible_row(&input, cx), 2.);
    scroll(cx, -100.);
    assert_eq!(visible_row(&input, cx), -7.);
    cx.simulate_input("y");
    assert_eq!(visible_row(&input, cx), 0.);

    press(cx, "a");
    cx.run_until_parked();
    assert_eq!(visible_row(&input, cx), 16.);
    cx.simulate_keystrokes("backspace");
    check(&input, cx, "|", (0, 0));
    assert_eq!(visible_row(&input, cx), 0.);
}

#[track_caller]
fn check_displayed(input: &Entity<TextInput>, cx: &mut VisualTestContext, expected: &str) {
    cx.run_until_parked();
    input.read_with(cx, |input, _| {
        assert_eq!(input.current_layout().unwrap().displayed_text(), expected);
    });
}

#[gpui::test]
fn markdown_markers_hide_except_on_the_caret_line(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 40.);
    cx.simulate_input("# Title");
    check_displayed(&input, cx, "# Title");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("- a **b** c");
    check_displayed(&input, cx, "Title\n- a **b** c");
    cx.simulate_keystrokes("enter enter");
    cx.simulate_input("1. __d__");
    check_displayed(&input, cx, "Title\n• a b c\n1. __d__");
    cx.simulate_keystrokes("up");
    check_displayed(&input, cx, "Title\n- a **b** c\n1. d");
    cx.simulate_keystrokes("up");
    check_displayed(&input, cx, "# Title\n• a b c\n1. d");
    input.read_with(cx, |input, _| {
        assert_eq!(input.text(), "# Title\n- a **b** c\n1. __d__");
    });
}

#[gpui::test]
fn only_real_markdown_is_hidden(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 40.);
    for (source, displayed) in [
        ("###### six", "six"),
        ("####### seven", "####### seven"),
        ("#tag", "#tag"),
        ("# ", "# "),
        ("  * nested", "  • nested"),
        ("-5 + 3", "-5 + 3"),
        ("*italic* _italic_", "*italic* _italic_"),
        ("***both***", "*both*"),
        ("**a *b* __c__**", "a *b* c"),
        ("**a****b**", "ab"),
        ("__init **x**", "__init x"),
        ("*a**b*", "*a**b*"),
        ("**中文。**中文", "中文。中文"),
        ("**open", "**open"),
        ("****", "****"),
        ("2 ** 3 ** 4", "2 ** 3 ** 4"),
        ("my__long__name", "my__long__name"),
    ] {
        input.update(cx, |input, cx| {
            input.set_text(&format!("{source}\n"), cx);
        });
        check_displayed(&input, cx, &format!("{displayed}\n"));
    }
}

#[gpui::test]
fn clicks_and_drags_map_to_the_source_behind_hidden_markers(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 40.);
    let none = Modifiers::default();
    cx.simulate_input("x **bold** y");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();

    // Nothing shifts until the button is released, so a shaky click selects nothing.
    let target = at(&input, cx, 4., 0.);
    cx.simulate_mouse_down(target, MouseButton::Left, none);
    check_displayed(&input, cx, "x bold y\n");
    cx.simulate_mouse_move(target + point(px(1.), px(0.)), MouseButton::Left, none);
    check_selected(&input, cx, "");
    cx.simulate_mouse_up(target, MouseButton::Left, none);
    check(&input, cx, "x **bo|ld** y\n", (6, 0));
    check_displayed(&input, cx, "x **bold** y\n");

    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    let (start, end) = (at(&input, cx, 2., 0.), at(&input, cx, 6., 0.));
    cx.simulate_mouse_down(start, MouseButton::Left, none);
    cx.simulate_mouse_move(end, MouseButton::Left, none);
    cx.simulate_mouse_up(end, MouseButton::Left, none);
    check_selected(&input, cx, "**bold**");
}

#[gpui::test]
fn headings_are_taller_and_rows_below_stay_clickable(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 6.);
    // 1.5 times the size: 4 chars per row, 36px tall.
    cx.simulate_input("# abcdef");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("**gh**");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let origin = input.read_with(cx, |input, _| {
        let layout = input.current_layout().unwrap();
        assert_eq!(layout.displayed_text(), "abcdef\ngh\n");
        assert_eq!(layout.height(), px(2. * 36. + 2. * LINE));
        input.last_bounds.unwrap().origin
    });
    let click = |cx: &mut VisualTestContext, x: f32, y: f32| {
        cx.simulate_click(origin + point(px(x * CHAR), px(y)), Modifiers::default());
        cx.run_until_parked();
        input.read_with(cx, |input, _| input.cursor_offset())
    };
    assert_eq!(click(cx, 1., 80.), "# abcdef\n**g".len());
    cx.simulate_keystrokes("down");
    assert_eq!(click(cx, 1.5, 60.), "# abcde".len());
}

#[gpui::test]
fn enter_continues_a_list_and_ends_it_on_an_empty_item(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 40.);
    cx.simulate_input("- a");
    cx.simulate_keystrokes("enter");
    check(&input, cx, "- a\n- |", (2, 1));
    cx.simulate_input("b");
    cx.simulate_keystrokes("left enter");
    check(&input, cx, "- a\n- \n- |b", (2, 2));
    press(cx, "z");
    check(&input, cx, "- a\n- |b", (2, 1));
    cx.simulate_keystrokes("end enter enter");
    check(&input, cx, "- a\n- b\n|", (0, 2));
    press(cx, "z");
    check(&input, cx, "- a\n- b\n- |", (2, 2));
}

#[gpui::test]
fn enter_keeps_the_list_style_and_counts_up(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 40.);
    for (line, expected) in [
        ("* a", "* a\n* |"),
        ("  + a", "  + a\n  + |"),
        ("9. a", "9. a\n10. |"),
        ("  1) a", "  1) a\n  2) |"),
        ("-a", "-a\n|"),
        ("1.5", "1.5\n|"),
    ] {
        input.update(cx, |input, cx| input.set_text(line, cx));
        cx.simulate_keystrokes("enter");
        let column = expected.lines().last().unwrap().len() - 1;
        check(&input, cx, expected, (column, 1));
    }

    // Before the marker, Enter only pushes the item down.
    input.update(cx, |input, cx| input.set_text("- a", cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("home enter");
    check(&input, cx, "\n|- a", (0, 1));
}

#[gpui::test]
fn tab_nests_a_list_item_and_shift_tab_moves_it_back(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 40.);
    cx.simulate_input("- a");
    cx.simulate_keystrokes("enter tab");
    check(&input, cx, "- a\n    - |", (6, 1));
    cx.simulate_input("b");
    cx.simulate_keystrokes("enter tab");
    cx.simulate_input("c");
    check(&input, cx, "- a\n    - b\n        - c|", (11, 2));
    cx.simulate_keystrokes("enter shift-tab shift-tab");
    check(&input, cx, "- a\n    - b\n        - c\n- |", (2, 3));
    check_displayed(&input, cx, "• a\n    • b\n        • c\n- ");
    press(cx, "z");
    check(&input, cx, "- a\n    - b\n        - c\n    - |", (6, 3));
}

#[gpui::test]
fn nested_numbers_start_at_one_and_continue_the_outer_list(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 40.);
    cx.simulate_input("1. a");
    cx.simulate_keystrokes("enter tab");
    cx.simulate_input("b");
    check(&input, cx, "1. a\n    1. b|", (8, 1));
    cx.simulate_keystrokes("enter");
    cx.simulate_input("c");
    cx.simulate_keystrokes("enter shift-tab");
    check(&input, cx, "1. a\n    1. b\n    2. c\n2. |", (3, 3));
    cx.simulate_keystrokes("tab");
    check(&input, cx, "1. a\n    1. b\n    2. c\n    3. |", (7, 3));
}

#[gpui::test]
fn tab_shifts_only_list_items_and_keeps_the_selection(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 40.);
    cx.simulate_input("plain");
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    input.read_with(cx, |input, _| assert_eq!(input.text(), "plain\t"));

    // Indentation from elsewhere, and the caret before the marker.
    for (line, expected) in [("\t- a", "|- a"), ("  - a", "|- a"), ("- a", "|- a")] {
        input.update(cx, |input, cx| input.set_text(line, cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("home shift-tab");
        check(&input, cx, expected, (0, 0));
    }

    input.update(cx, |input, cx| {
        input.set_text("1. a\n2. b\nx\n- 中\n- d", cx)
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("home shift-up shift-up shift-up shift-up tab");
    check_selected(&input, cx, "1. a\n    2. b\nx\n    - 中\n");
    let shifted = "    |1. a\n    2. b\nx\n    - 中\n- d";
    check(&input, cx, shifted, (4, 0));
    cx.simulate_keystrokes("shift-tab");
    check(&input, cx, "|1. a\n2. b\nx\n- 中\n- d", (0, 0));
    check_selected(&input, cx, "1. a\n2. b\nx\n- 中\n");
    press(cx, "z");
    check(&input, cx, shifted, (4, 0));
}

#[gpui::test]
fn enter_on_an_empty_nested_item_moves_it_out_one_level_at_a_time(cx: &mut TestAppContext) {
    let (input, cx) = open(cx, 40.);
    cx.simulate_input("1. a");
    cx.simulate_keystrokes("enter tab");
    cx.simulate_input("b");
    cx.simulate_keystrokes("enter tab enter");
    check(&input, cx, "1. a\n    1. b\n    2. |", (7, 2));
    cx.simulate_keystrokes("enter");
    check(&input, cx, "1. a\n    1. b\n2. |", (3, 2));
    cx.simulate_keystrokes("enter");
    check(&input, cx, "1. a\n    1. b\n|", (0, 2));
    press(cx, "z");
    check(&input, cx, "1. a\n    1. b\n2. |", (3, 2));
    press(cx, "z");
    check(&input, cx, "1. a\n    1. b\n    2. |", (7, 2));
}
