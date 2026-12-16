use std::path::PathBuf;

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyBinding, MouseButton,
    ScrollHandle, Window, actions, div, prelude::*, px,
};

use crate::{
    input::{Edited, TextInput},
    notes::NoteEntry,
};

actions!(
    note_list,
    [SelectPrevious, SelectNext, Confirm, Cancel, Delete]
);

pub enum NoteListEvent {
    Open(PathBuf),
    Delete(PathBuf),
    Dismiss,
}

pub struct NoteList {
    entries: Vec<NoteEntry>,
    filter: Entity<TextInput>,
    /// Index into the entries that match the filter.
    selected: usize,
    scroll: ScrollHandle,
}

impl EventEmitter<NoteListEvent> for NoteList {}

impl NoteList {
    pub fn new(entries: Vec<NoteEntry>, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| TextInput::new("Search titles…", cx));
        cx.subscribe(&filter, |this: &mut Self, _, _: &Edited, cx| {
            this.select(0, cx);
        })
        .detach();
        Self {
            entries,
            filter,
            selected: 0,
            scroll: ScrollHandle::new(),
        }
    }

    /// Keeps the filter and, as far as possible, the position of the selection.
    pub fn set_entries(&mut self, entries: Vec<NoteEntry>, cx: &mut Context<Self>) {
        self.entries = entries;
        let last = self.matches(cx).len().saturating_sub(1);
        self.select(self.selected.min(last), cx);
    }

    fn matches(&self, cx: &App) -> Vec<&NoteEntry> {
        let filter = self.filter.read(cx).text().trim().to_lowercase();
        self.entries
            .iter()
            .filter(|entry| entry.title.to_lowercase().contains(&filter))
            .collect()
    }

    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        self.selected = index;
        self.scroll.scroll_to_item(index);
        cx.notify();
    }

    fn select_previous(&mut self, _: &SelectPrevious, _: &mut Window, cx: &mut Context<Self>) {
        self.select(self.selected.saturating_sub(1), cx);
    }

    fn select_next(&mut self, _: &SelectNext, _: &mut Window, cx: &mut Context<Self>) {
        let last = self.matches(cx).len().saturating_sub(1);
        self.select((self.selected + 1).min(last), cx);
    }

    fn selected_path(&self, cx: &App) -> Option<PathBuf> {
        Some(self.matches(cx).get(self.selected)?.path.clone())
    }

    fn confirm(&mut self, _: &Confirm, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) = self.selected_path(cx) {
            cx.emit(NoteListEvent::Open(path));
        }
    }

    fn delete(&mut self, _: &Delete, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) = self.selected_path(cx) {
            cx.emit(NoteListEvent::Delete(path));
        }
    }

    fn cancel(&mut self, _: &Cancel, _: &mut Window, cx: &mut Context<Self>) {
        cx.emit(NoteListEvent::Dismiss);
    }
}

impl Focusable for NoteList {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.filter.focus_handle(cx)
    }
}

impl Render for NoteList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let color = window.text_style().color;
        let rows: Vec<_> = self
            .matches(cx)
            .into_iter()
            .enumerate()
            .map(|(index, entry)| {
                let path = entry.path.clone();
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .px(px(12.))
                    .py(px(4.))
                    .cursor_pointer()
                    .when(index == self.selected, |row| row.bg(color.opacity(0.2)))
                    .hover(|row| row.bg(color.opacity(0.1)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |_, _, _, cx| cx.emit(NoteListEvent::Open(path.clone()))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(entry.title.clone()),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(11.))
                            .text_color(color.opacity(0.6))
                            .child(entry.modified_label()),
                    )
            })
            .collect();
        let is_empty = rows.is_empty();
        div()
            .key_context("NoteList")
            .on_action(cx.listener(Self::select_previous))
            .on_action(cx.listener(Self::select_next))
            .on_action(cx.listener(Self::confirm))
            .on_action(cx.listener(Self::cancel))
            .on_action(cx.listener(Self::delete))
            .size_full()
            .flex()
            .flex_col()
            .text_size(px(14.))
            .child(div().flex_none().h(px(32.)).child(self.filter.clone()))
            .child(
                div()
                    .id("notes")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .children(rows)
                    .when(is_empty, |list| {
                        list.child(
                            div()
                                .px(px(12.))
                                .text_color(color.opacity(0.6))
                                .child("No matching notes"),
                        )
                    }),
            )
    }
}

/// Call after `input::bind_keys`: these replace some of its keys while the list is open.
pub fn bind_keys(cx: &mut App) {
    let context = Some("NoteList > TextInput");
    cx.bind_keys([
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("enter", Confirm, context),
        KeyBinding::new("escape", Cancel, context),
        KeyBinding::new(shortcut!("backspace"), Delete, context),
    ]);
}

#[cfg(test)]
mod tests;
