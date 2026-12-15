use std::ops::Range;

use gpui::SharedString;

const MAX_UNDO_STEPS: usize = 1000;

#[derive(Clone)]
pub struct Snapshot {
    pub content: SharedString,
    pub selected_range: Range<usize>,
    pub selection_reversed: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum EditKind {
    /// Consecutive edits of this kind undo together.
    Typing,
    /// Consecutive edits of this kind undo together.
    Deleting,
    /// Always its own undo step.
    Single,
}

#[derive(Default)]
pub struct History {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    open_group: Option<EditKind>,
}

impl History {
    pub fn record(&mut self, before: Snapshot, kind: EditKind) {
        self.redo.clear();
        if kind == EditKind::Single || self.open_group != Some(kind) {
            if self.undo.len() == MAX_UNDO_STEPS {
                self.undo.remove(0);
            }
            self.undo.push(before);
        }
        self.open_group = Some(kind);
    }

    /// Makes the next edit start a new undo step.
    pub fn end_group(&mut self) {
        self.open_group = None;
    }

    pub fn undo(&mut self, current: Snapshot) -> Option<Snapshot> {
        self.end_group();
        // Steps that changed nothing, such as a cancelled IME composition, are skipped.
        while let Some(previous) = self.undo.pop() {
            if previous.content != current.content {
                self.redo.push(current);
                return Some(previous);
            }
        }
        None
    }

    pub fn redo(&mut self, current: Snapshot) -> Option<Snapshot> {
        self.end_group();
        let next = self.redo.pop()?;
        self.undo.push(current);
        Some(next)
    }
}
