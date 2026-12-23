// Adapted from gpui 0.3.0 examples/input.rs (Apache-2.0).
use std::ops::Range;

use gpui::{
    App, Bounds, ClipboardItem, ContentMask, Context, CursorStyle, DispatchPhase, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable,
    GlobalElementId, KeyBinding, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PaintQuad, Pixels, Point, ScrollEvent, SharedString, Style, TextRun, TextStyle,
    UTF16Selection, UnderlineStyle, Window, actions, div, fill, point, prelude::*, px, relative,
    rgba, size,
};
use unicode_segmentation::*;

use crate::history::{EditKind, History, Snapshot};
use crate::layout::{Caret, Line, Piece, TextLayout};
use crate::markdown::{self, Shift, SpanKind};

const PADDING_X: Pixels = px(12.);
const LINE_HEIGHT: Pixels = px(24.);
/// Text size of `#`, `##` and `###`, relative to the rest. Deeper headings are only bold.
const HEADING_SCALES: [f32; 3] = [1.5, 1.25, 1.125];

actions!(
    text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        Up,
        Down,
        Newline,
        Indent,
        Outdent,
        SelectLeft,
        SelectRight,
        SelectUp,
        SelectDown,
        SelectAll,
        Home,
        End,
        ShowCharacterPalette,
        Paste,
        Cut,
        Copy,
        Undo,
        Redo,
    ]
);

/// Emitted whenever the user changes the text.
pub struct Edited;

impl EventEmitter<Edited> for TextInput {}

pub struct TextInput {
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    /// See [`Caret::at_row_end`].
    at_row_end: bool,
    /// The x position that consecutive up / down presses aim for.
    goal_x: Option<Pixels>,
    history: History,
    scroll_top: Pixels,
    /// Scroll the caret into view on the next frame.
    reveal_caret: bool,
    last_layout: Option<TextLayout>,
    /// Bounds of the whole text, including the rows scrolled out of view.
    last_bounds: Option<Bounds<Pixels>>,
    is_selecting: bool,
    /// The line around this offset shows its Markdown markers. Follows the caret, except while
    /// selecting with the mouse, when text must not shift under the pointer.
    revealed_offset: usize,
}

impl TextInput {
    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx)
        }
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx)
        }
    }

    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertically(-1, false, window, cx);
    }

    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertically(1, false, window, cx);
    }

    fn select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertically(-1, true, window, cx);
    }

    fn select_down(&mut self, _: &SelectDown, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertically(1, true, window, cx);
    }

    fn move_vertically(
        &mut self,
        rows: isize,
        extend_selection: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(layout) = self.current_layout() else {
            return;
        };
        let from = if extend_selection || self.selected_range.is_empty() {
            self.caret()
        } else {
            Caret {
                offset: if rows < 0 {
                    self.selected_range.start
                } else {
                    self.selected_range.end
                },
                at_row_end: false,
            }
        };
        let goal_x = self.goal_x.unwrap_or(layout.caret_position(from).x);
        let target = layout
            .row_for_caret(from)
            .checked_add_signed(rows)
            .filter(|row_ix| *row_ix < layout.row_count())
            .map(|row_ix| layout.caret_in_row(row_ix, goal_x));
        let caret = target.unwrap_or(Caret {
            offset: if rows < 0 { 0 } else { self.content.len() },
            at_row_end: false,
        });
        if extend_selection {
            self.select_to(caret.offset, window, cx);
            self.at_row_end = caret.at_row_end;
        } else {
            self.move_to_caret(caret, window, cx);
        }
        self.goal_x = target.map(|_| goal_x);
    }

    fn newline(&mut self, _: &Newline, window: &mut Window, cx: &mut Context<Self>) {
        let start = self.selected_range.start;
        let line_start = self.content[..start].rfind('\n').map_or(0, |ix| ix + 1);
        let line = self.content[line_start..].split('\n').next().unwrap_or("");
        let prefix = markdown::list_prefix(line).filter(|prefix| start >= line_start + prefix.len);
        let Some(prefix) = prefix else {
            self.replace_text_in_range(None, "\n", window, cx);
            return;
        };
        if self.selected_range.is_empty() && line[prefix.len..].trim().is_empty() {
            // Enter on an empty item moves it one level out, or ends the list at the outermost level.
            let above = &self.content[..line_start];
            let outer = markdown::shifted_prefix(above, line, Shift::Outdent).unwrap_or_default();
            let range = line_start..line_start + line.len();
            self.history.end_group();
            self.record_edit(&range, &outer);
            self.history.end_group();
            self.replace(range, &outer, window, cx);
        } else {
            self.replace_text_in_range(None, &format!("\n{}", prefix.next), window, cx);
        }
    }

    fn indent(&mut self, _: &Indent, window: &mut Window, cx: &mut Context<Self>) {
        self.shift_list_items(Shift::Indent, window, cx);
    }

    fn outdent(&mut self, _: &Outdent, window: &mut Window, cx: &mut Context<Self>) {
        self.shift_list_items(Shift::Outdent, window, cx);
    }

    /// Moves every list item the selection touches by one level. Without any, the key keeps its
    /// default behavior.
    fn shift_list_items(&mut self, shift: Shift, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked_range.is_some() {
            cx.propagate();
            return;
        }
        let Range { start, end } = self.selected_range;
        // A selection that stops at the start of a line does not touch that line.
        let last = if start < end && self.content[..end].ends_with('\n') {
            end - 1
        } else {
            end
        };
        let block_start = self.content[..start].rfind('\n').map_or(0, |ix| ix + 1);
        let block_end = self.content[last..]
            .find('\n')
            .map_or(self.content.len(), |ix| last + ix);
        let mut lines = self.content[block_start..block_end].lines();
        if !lines.any(|line| markdown::list_prefix(line).is_some()) {
            cx.propagate();
            return;
        }

        let mut content = self.content[..block_start].to_owned();
        let mut selected_range = self.selected_range.clone();
        let mut line_start = block_start;
        for line in self.content[block_start..block_end].split_inclusive('\n') {
            let line_end = line_start + line.len();
            let new_start = content.len();
            let prefix = markdown::shifted_prefix(&content, line, shift);
            let old_len = markdown::list_prefix(line).map_or(0, |prefix| prefix.len);
            match &prefix {
                Some(prefix) => content.extend([prefix, &line[old_len..]]),
                None => content.push_str(line),
            }
            let new_len = prefix.map_or(old_len, |prefix| prefix.len());
            for (old, new) in [
                (start, &mut selected_range.start),
                (end, &mut selected_range.end),
            ] {
                if (line_start..=line_end).contains(&old) {
                    // Keeps the distance to the item's text, even from inside the marker.
                    *new = new_start + (new_len + old - line_start).saturating_sub(old_len);
                }
            }
            line_start = line_end;
        }
        if end > block_end {
            selected_range.end = content.len() + end - block_end;
        }
        content.push_str(&self.content[block_end..]);
        if content == *self.content {
            return;
        }
        self.history.record(self.snapshot(), EditKind::Single);
        let shifted = Snapshot {
            content: content.into(),
            selected_range,
            selection_reversed: self.selection_reversed,
        };
        self.restore(shifted, window, cx);
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), window, cx);
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), window, cx);
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx);
        self.reveal_caret = false;
    }

    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(row) = self.current_row() {
            self.move_to(row.start, window, cx);
        }
    }

    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(row) = self.current_row() {
            let caret = Caret {
                offset: row.end,
                at_row_end: true,
            };
            self.move_to_caret(caret, window, cx);
        }
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = self.cursor_offset();
        self.delete_selection_or(self.previous_boundary(cursor)..cursor, window, cx);
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = self.cursor_offset();
        self.delete_selection_or(cursor..self.next_boundary(cursor), window, cx);
    }

    fn delete_selection_or(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.selected_range.is_empty() || self.marked_range.is_some() {
            self.replace_text_in_range(None, "", window, cx);
        } else if range.is_empty() {
            window.play_system_bell();
        } else {
            self.record_edit(&range, "");
            self.replace(range, "", window, cx);
        }
    }

    fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked_range.is_none()
            && let Some(snapshot) = self.history.undo(self.snapshot())
        {
            self.restore(snapshot, window, cx);
        }
    }

    fn redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked_range.is_none()
            && let Some(snapshot) = self.history.redo(self.snapshot())
        {
            self.restore(snapshot, window, cx);
        }
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            content: self.content.clone(),
            selected_range: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
        }
    }

    fn restore(&mut self, snapshot: Snapshot, window: &Window, cx: &mut Context<Self>) {
        self.content = snapshot.content;
        self.selected_range = snapshot.selected_range;
        self.selection_reversed = snapshot.selection_reversed;
        self.caret_changed();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(Edited);
        cx.notify();
    }

    /// Call before replacing `range` with `new_text`.
    fn record_edit(&mut self, range: &Range<usize>, new_text: &str) {
        let is_space = |c: char| c.is_whitespace();
        let kind = if !self.selected_range.is_empty() {
            EditKind::Single
        } else if new_text.is_empty() {
            EditKind::Deleting
        } else if range.is_empty() && new_text != "\n" && new_text.graphemes(true).count() == 1 {
            let starts_word =
                !new_text.starts_with(is_space) && self.content[..range.start].ends_with(is_space);
            if starts_word {
                self.history.end_group();
            }
            EditKind::Typing
        } else {
            EditKind::Single
        };
        self.history.record(self.snapshot(), kind);
    }

    fn replace(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.selection_reversed = false;
        self.caret_changed();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(Edited);
        cx.notify();
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_selecting = true;
        window.request_virtual_keyboard();

        if event.modifiers.shift {
            self.select_to(
                self.caret_for_mouse_position(event.position).offset,
                window,
                cx,
            );
        } else {
            self.move_to_caret(self.caret_for_mouse_position(event.position), window, cx)
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if self.is_selecting {
            self.is_selecting = false;
            self.reveal_caret = true;
            cx.notify();
        }
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting && event.dragging() {
            self.select_to(
                self.caret_for_mouse_position(event.position).offset,
                window,
                cx,
            );
        }
    }

    fn on_scroll(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        // The next prepaint clamps this to the text.
        self.scroll_top -= event.delta.pixel_delta(LINE_HEIGHT).y;
        cx.notify();
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.replace_text_in_range(None, &normalize_newlines(&text), window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }
    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        let caret = Caret {
            offset,
            at_row_end: false,
        };
        self.move_to_caret(caret, window, cx);
    }

    fn move_to_caret(&mut self, caret: Caret, window: &Window, cx: &mut Context<Self>) {
        self.selected_range = caret.offset..caret.offset;
        self.selection_reversed = false;
        self.caret_changed();
        self.at_row_end = caret.at_row_end;
        self.history.end_group();
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn caret(&self) -> Caret {
        Caret {
            offset: self.cursor_offset(),
            at_row_end: self.at_row_end,
        }
    }

    /// The last painted layout, unless the text has changed since.
    fn current_layout(&self) -> Option<&TextLayout> {
        self.last_layout
            .as_ref()
            .filter(|layout| layout.text == self.content)
    }

    fn current_row(&self) -> Option<Range<usize>> {
        let layout = self.current_layout()?;
        Some(layout.row_range(layout.row_for_caret(self.caret())))
    }

    fn caret_for_mouse_position(&self, position: Point<Pixels>) -> Caret {
        match (self.last_bounds, self.current_layout()) {
            (Some(bounds), Some(layout)) => layout.caret_at(position - bounds.origin),
            _ => self.caret(),
        }
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        self.caret_changed();
        self.history.end_group();
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn caret_changed(&mut self) {
        self.reveal_caret = true;
        self.at_row_end = false;
        self.goal_x = None;
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;

        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }

        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;

        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }

        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    pub fn text(&self) -> SharedString {
        self.content.clone()
    }

    /// Replaces everything with a loaded note. This is not an edit, so it cannot be undone.
    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.content = normalize_newlines(text).into();
        self.selected_range = self.content.len()..self.content.len();
        self.selection_reversed = false;
        self.marked_range = None;
        self.history = History::default();
        self.caret_changed();
        cx.notify();
    }

    pub fn new(placeholder: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            content: "".into(),
            placeholder: placeholder.into(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            at_row_end: false,
            goal_x: None,
            history: History::default(),
            scroll_top: px(0.),
            reveal_caret: false,
            last_layout: None,
            last_bounds: None,
            is_selecting: false,
            revealed_offset: 0,
        }
    }
}

fn normalize_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        self.caret_changed();
        self.history.end_group();
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        self.history.end_group();
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        // A composition was recorded when it started.
        if self.marked_range.take().is_some() {
            self.history.end_group();
        } else {
            self.record_edit(&range, new_text);
        }
        self.replace(range, new_text, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        if self.marked_range.is_none() {
            self.history.record(self.snapshot(), EditKind::Single);
        }
        self.replace(range.clone(), new_text, window, cx);
        if !new_text.is_empty() {
            self.marked_range = Some(range.start..range.start + new_text.len());
        } else {
            self.marked_range = None;
        }
        let insertion_start_utf16 = self.offset_to_utf16(range.start);
        let inserted_length_utf16 = new_text.encode_utf16().count();
        if let Some(selected) = new_selected_range_utf16 {
            self.selected_range = self.range_from_utf16(
                &(insertion_start_utf16 + selected.start.min(inserted_length_utf16)
                    ..insertion_start_utf16 + selected.end.min(inserted_length_utf16)),
            );
        }
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.current_layout()?;
        let range = self.range_from_utf16(&range_utf16);
        let first_row = layout.range_bounds(&range).into_iter().next();
        let local = first_row.unwrap_or_else(|| {
            let caret = Caret {
                offset: range.start,
                at_row_end: false,
            };
            Bounds::new(
                layout.caret_position(caret),
                size(px(0.), layout.caret_height(caret)),
            )
        });
        Some(local + bounds.origin)
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        self.current_layout()
            .map(|layout| layout.range_bounds(&range))
            .unwrap_or_default()
            .into_iter()
            .map(|local| local + bounds.origin)
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let line_point = self.last_bounds?.localize(&point)?;
        let caret = self.current_layout()?.caret_at(line_point);
        Some(self.offset_to_utf16(caret.offset))
    }
}

struct TextElement {
    input: Entity<TextInput>,
}

struct PrepaintState {
    text_bounds: Bounds<Pixels>,
    layout: Option<TextLayout>,
    cursor: Option<PaintQuad>,
    selection: Vec<PaintQuad>,
}

fn shape(
    input: &TextInput,
    revealed_offset: usize,
    style: &TextStyle,
    wrap_width: Pixels,
    window: &Window,
) -> TextLayout {
    if input.content.is_empty() {
        let run = TextRun {
            color: style.color.opacity(0.4),
            ..style.to_run(input.placeholder.len())
        };
        let placeholder = input.placeholder.to_string();
        let line = shape_line(
            placeholder,
            &[run],
            Vec::new(),
            1.,
            style,
            wrap_width,
            window,
        );
        return TextLayout::new(input.content.clone(), vec![line]);
    }
    let mut start = 0;
    let lines = input
        .content
        .split('\n')
        .map(|source| {
            let end = start + source.len();
            let is_revealed = (start..=end).contains(&revealed_offset);
            let marked = input.marked_range.as_ref().map_or(0..0, |marked| {
                marked.start.clamp(start, end) - start..marked.end.clamp(start, end) - start
            });
            start = end + 1;
            shape_markdown(source, is_revealed, marked, style, wrap_width, window)
        })
        .collect();
    TextLayout::new(input.content.clone(), lines)
}

/// `marked` is the part being composed with an IME.
fn shape_markdown(
    source: &str,
    is_revealed: bool,
    marked: Range<usize>,
    style: &TextStyle,
    wrap_width: Pixels,
    window: &Window,
) -> Line {
    let parsed = markdown::parse(source);
    let mut text = String::new();
    let mut runs = Vec::new();
    let mut pieces = Vec::new();
    for span in parsed.spans {
        let display_start = text.len();
        let is_marker = span.kind != SpanKind::Text;
        match span.kind {
            SpanKind::Bullet if !is_revealed => text.push_str("• "),
            _ if is_marker && !is_revealed => {}
            _ => text.push_str(&source[span.range.clone()]),
        }
        let display = display_start..text.len();

        let mut run = style.to_run(display.len());
        if span.bold || parsed.heading.is_some() {
            run.font = run.font.bold();
        }
        if is_marker && is_revealed {
            run.color = run.color.opacity(0.5);
        }
        let marked = marked.start.clamp(span.range.start, span.range.end)
            ..marked.end.clamp(span.range.start, span.range.end);
        if marked.is_empty() || display.len() != span.range.len() {
            runs.push(run);
        } else {
            let underline = Some(UnderlineStyle {
                color: Some(run.color),
                thickness: px(1.0),
                wavy: false,
            });
            runs.extend([
                TextRun {
                    len: marked.start - span.range.start,
                    ..run.clone()
                },
                TextRun {
                    len: marked.len(),
                    underline,
                    ..run.clone()
                },
                TextRun {
                    len: span.range.end - marked.end,
                    ..run
                },
            ]);
        }
        pieces.push(Piece {
            source: span.range,
            display,
            is_opening: span.kind == SpanKind::Opening,
        });
    }
    let scale = parsed
        .heading
        .and_then(|level| HEADING_SCALES.get(level - 1))
        .copied()
        .unwrap_or(1.);
    shape_line(text, &runs, pieces, scale, style, wrap_width, window)
}

fn shape_line(
    text: String,
    runs: &[TextRun],
    pieces: Vec<Piece>,
    scale: f32,
    style: &TextStyle,
    wrap_width: Pixels,
    window: &Window,
) -> Line {
    let font_size = style.font_size.to_pixels(window.rem_size()) * scale;
    let shaped = window
        .text_system()
        .shape_text(text.into(), font_size, runs, Some(wrap_width), None)
        .unwrap()
        .remove(0);
    Line {
        shaped,
        pieces,
        row_height: LINE_HEIGHT * scale,
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        let style = window.text_style();
        let revealed_offset = if input.is_selecting {
            input.revealed_offset
        } else {
            input.cursor_offset()
        };
        let layout = shape(input, revealed_offset, &style, bounds.size.width, window);

        let caret_position = layout.caret_position(input.caret());
        let caret_height = layout.caret_height(input.caret());
        let mut scroll_top = input.scroll_top;
        if input.reveal_caret {
            scroll_top = scroll_top
                .max(caret_position.y + caret_height - bounds.size.height)
                .min(caret_position.y);
        }
        let max_scroll_top = (layout.height() - bounds.size.height).max(px(0.));
        let scroll_top = scroll_top.clamp(px(0.), max_scroll_top);
        let text_bounds = Bounds::new(
            point(bounds.origin.x, bounds.origin.y - scroll_top),
            size(bounds.size.width, layout.height().max(bounds.size.height)),
        );

        let cursor = input.selected_range.is_empty().then(|| {
            fill(
                Bounds::new(
                    text_bounds.origin + caret_position,
                    size(px(2.), caret_height),
                ),
                style.color,
            )
        });
        let selection = layout
            .range_bounds(&input.selected_range)
            .into_iter()
            .map(|local| fill(local + text_bounds.origin, rgba(0x3311ff30)))
            .collect();
        self.input.update(cx, |input, _cx| {
            input.scroll_top = scroll_top;
            input.reveal_caret = false;
            input.revealed_offset = revealed_offset;
        });
        PrepaintState {
            text_bounds,
            layout: Some(layout),
            cursor,
            selection,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let text_bounds = prepaint.text_bounds;
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(text_bounds, self.input.clone()),
            cx,
        );
        // Listen on the window, not the element, so a drag keeps selecting outside the note.
        let input = self.input.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble {
                input.update(cx, |input, cx| input.on_mouse_move(event, window, cx));
            }
        });
        let layout = prepaint.layout.take().unwrap();
        // Only clip vertically: a caret at the end of a full row reaches into the padding.
        let mask = ContentMask {
            bounds: Bounds::new(
                point(bounds.origin.x - PADDING_X, bounds.origin.y),
                size(bounds.size.width + PADDING_X * 2., bounds.size.height),
            ),
        };
        window.with_content_mask(Some(mask), |window| {
            for selection in prepaint.selection.drain(..) {
                window.paint_quad(selection)
            }
            layout.paint(text_bounds.origin, window, cx);
            if focus_handle.is_focused(window)
                && let Some(cursor) = prepaint.cursor.take()
            {
                window.paint_quad(cursor);
            }
        });

        self.input.update(cx, |input, _cx| {
            input.last_layout = Some(layout);
            input.last_bounds = Some(text_bounds);
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .key_context("TextInput")
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::newline))
            .on_action(cx.listener(Self::indent))
            .on_action(cx.listener(Self::outdent))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .size_full()
            .px(PADDING_X)
            .on_scroll(cx.listener(Self::on_scroll))
            .line_height(LINE_HEIGHT)
            .text_size(px(16.))
            .child(TextElement { input: cx.entity() })
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, None),
        KeyBinding::new("delete", Delete, None),
        KeyBinding::new("left", Left, None),
        KeyBinding::new("right", Right, None),
        KeyBinding::new("up", Up, None),
        KeyBinding::new("down", Down, None),
        KeyBinding::new("enter", Newline, None),
        KeyBinding::new("tab", Indent, None),
        KeyBinding::new("shift-tab", Outdent, None),
        KeyBinding::new("shift-left", SelectLeft, None),
        KeyBinding::new("shift-right", SelectRight, None),
        KeyBinding::new("shift-up", SelectUp, None),
        KeyBinding::new("shift-down", SelectDown, None),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-a"
            } else {
                "ctrl-a"
            },
            SelectAll,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-v"
            } else {
                "ctrl-v"
            },
            Paste,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-c"
            } else {
                "ctrl-c"
            },
            Copy,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-x"
            } else {
                "ctrl-x"
            },
            Cut,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-z"
            } else {
                "ctrl-z"
            },
            Undo,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-shift-z"
            } else {
                "ctrl-y"
            },
            Redo,
            None,
        ),
        KeyBinding::new("home", Home, None),
        KeyBinding::new("end", End, None),
        KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, None),
    ]);
}

#[cfg(test)]
mod tests;
