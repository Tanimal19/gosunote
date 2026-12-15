use std::ops::Range;

use gpui::{
    App, Bounds, Pixels, Point, SharedString, TextAlign, Window, WrappedLine, point, px, size,
};

const SELECTED_NEWLINE_WIDTH: Pixels = px(6.);

/// A row on screen: a hard line, or one piece of it when it soft-wraps.
struct Row {
    /// Byte range in the text, without the trailing `\n`.
    range: Range<usize>,
    line_ix: usize,
    line_start: usize,
    /// Where the row begins within the unwrapped line.
    x: Pixels,
}

/// A caret position. The offset of a soft wrap is both the end of one row and the start of
/// the next, and `at_row_end` picks the former.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caret {
    pub offset: usize,
    pub at_row_end: bool,
}

pub struct TextLayout {
    pub text: SharedString,
    lines: Vec<WrappedLine>,
    rows: Vec<Row>,
    line_height: Pixels,
}

impl TextLayout {
    /// `lines` are the shaped lines of `text`, or of a placeholder when `text` is empty.
    pub fn new(text: SharedString, lines: Vec<WrappedLine>, line_height: Pixels) -> Self {
        let mut rows = Vec::new();
        let mut line_start = 0;
        for (line_ix, line) in lines.iter().enumerate() {
            let mut start = 0;
            let mut x = px(0.);
            for boundary in line.wrap_boundaries() {
                let glyph = &line.runs()[boundary.run_ix].glyphs[boundary.glyph_ix];
                rows.push(Row {
                    range: line_start + start..line_start + glyph.index,
                    line_ix,
                    line_start,
                    x,
                });
                start = glyph.index;
                x = glyph.position.x;
            }
            rows.push(Row {
                range: line_start + start..line_start + line.len(),
                line_ix,
                line_start,
                x,
            });
            line_start += line.len() + 1;
        }
        if text.is_empty() {
            rows.truncate(1);
            rows[0].range = 0..0;
        }
        Self {
            text,
            lines,
            rows,
            line_height,
        }
    }

    pub fn height(&self) -> Pixels {
        self.line_height * self.rows.len()
    }

    pub fn line_height(&self) -> Pixels {
        self.line_height
    }

    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn row_range(&self, row_ix: usize) -> Range<usize> {
        self.rows[row_ix].range.clone()
    }

    pub fn row_for_caret(&self, caret: Caret) -> usize {
        let row_ix = self
            .rows
            .partition_point(|row| row.range.start <= caret.offset)
            .saturating_sub(1);
        if caret.at_row_end && row_ix > 0 && self.rows[row_ix - 1].range.end == caret.offset {
            row_ix - 1
        } else {
            row_ix
        }
    }

    fn x_in_row(&self, row_ix: usize, offset: usize) -> Pixels {
        let row = &self.rows[row_ix];
        let line = &self.lines[row.line_ix].unwrapped_layout;
        line.x_for_index(offset - row.line_start) - row.x
    }

    pub fn caret_position(&self, caret: Caret) -> Point<Pixels> {
        let row_ix = self.row_for_caret(caret);
        point(
            self.x_in_row(row_ix, caret.offset),
            self.line_height * row_ix,
        )
    }

    pub fn caret_in_row(&self, row_ix: usize, x: Pixels) -> Caret {
        let row = &self.rows[row_ix];
        let line = &self.lines[row.line_ix].unwrapped_layout;
        let x = x.max(px(0.)) + row.x;
        let mut index = line.closest_index_for_x(x);
        // gpui resolves every x past the start of a line's last glyph to the end of the line.
        if index == line.len
            && let Some(glyph) = line.runs.last().and_then(|run| run.glyphs.last())
            && x < (glyph.position.x + line.width) / 2.
        {
            index = glyph.index;
        }
        let offset = row.line_start + index;
        let offset = offset.clamp(row.range.start, row.range.end);
        Caret {
            offset,
            at_row_end: offset == row.range.end,
        }
    }

    pub fn caret_at(&self, position: Point<Pixels>) -> Caret {
        if position.y < px(0.) {
            return Caret {
                offset: 0,
                at_row_end: false,
            };
        }
        let row_ix = (position.y / self.line_height) as usize;
        if row_ix >= self.rows.len() {
            return Caret {
                offset: self.text.len(),
                at_row_end: false,
            };
        }
        self.caret_in_row(row_ix, position.x)
    }

    /// One rectangle per row that `range` touches, relative to the text origin.
    pub fn range_bounds(&self, range: &Range<usize>) -> Vec<Bounds<Pixels>> {
        let mut bounds = Vec::new();
        for (row_ix, row) in self.rows.iter().enumerate() {
            let start = range.start.max(row.range.start);
            let end = range.end.min(row.range.end);
            if start > end {
                continue;
            }
            let x = self.x_in_row(row_ix, start);
            let mut width = self.x_in_row(row_ix, end) - x;
            let ends_with_newline = self.text.as_bytes().get(row.range.end) == Some(&b'\n');
            if ends_with_newline && range.end > row.range.end {
                width += SELECTED_NEWLINE_WIDTH;
            }
            if width > px(0.) {
                bounds.push(Bounds::new(
                    point(x, self.line_height * row_ix),
                    size(width, self.line_height),
                ));
            }
        }
        bounds
    }

    pub fn paint(&self, mut origin: Point<Pixels>, window: &mut Window, cx: &mut App) {
        for line in &self.lines {
            line.paint(origin, self.line_height, TextAlign::Left, None, window, cx)
                .unwrap();
            origin.y += line.size(self.line_height).height;
        }
    }
}
