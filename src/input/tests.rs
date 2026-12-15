use gpui::{Modifiers, TestAppContext, VisualTestContext, point};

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
            .w(px(self.chars_per_row * CHAR + 1.))
            .child(self.input.clone())
    }
}

fn open(
    cx: &mut TestAppContext,
    chars_per_row: f32,
) -> (Entity<TextInput>, &mut VisualTestContext) {
    cx.update(bind_keys);
    let (host, cx) = cx.add_window_view(|window, cx| {
        let input = cx.new(TextInput::new);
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
    let height = input.read_with(cx, |input, _| input.last_bounds.unwrap().size.height);
    assert_eq!(height, px(3. * LINE));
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

    cx.simulate_click(point(px(CHAR), px(1.5 * LINE)), Modifiers::default());
    check(&input, cx, "abcde|f\n中", (1, 1));
    cx.simulate_keystrokes("shift-right shift-right");
    cx.simulate_keystrokes("backspace");
    check(&input, cx, "abcde|中", (1, 1));
}
