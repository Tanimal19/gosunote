use std::ops::Range;

use gpui::{
    App, Bounds, Pixels, Point, SharedString, TextAlign, Window, WrappedLine, point, px, size,
};

const SELECTED_NEWLINE_WIDTH: Pixels = px(6.);

/// A stretch of a line's source and what is displayed for it: the same text, nothing (a hidden
/// marker), or a substitute (a bullet).
pub struct Piece {
    /// Byte range in the line's source.
    pub source: Range<usize>,
    /// Byte range in the displayed line.
    pub display: Range<usize>,
    /// Whether this starts bold text.
    pub is_opening: bool,
}

pub struct Line {
    pub shaped: WrappedLine,
    /// Cover the whole line in order. Empty for a placeholder.
    pub pieces: Vec<Piece>,
    pub row_height: Pixels,
}

impl Line {
    fn source_len(&self) -> usize {
        self.pieces.last().map_or(0, |piece| piece.source.end)
    }

    fn to_display(&self, source: usize) -> usize {
        let Some(piece) = self.pieces.iter().find(|piece| source <= piece.source.end) else {
            return 0;
        };
        if source == piece.source.start {
            piece.display.start
        } else if piece.source.len() == piece.display.len() {
            piece.display.start + source - piece.source.start
        } else {
            piece.display.end
        }
    }

    /// Next to hidden markers, picks the side outside bold text, so that selecting all
    /// of that text includes both of its markers.
    fn to_source(&self, display: usize) -> usize {
        for piece in &self.pieces {
            let is_hidden = piece.display.is_empty();
            if display == piece.display.start && (piece.is_opening || !is_hidden) {
                return piece.source.start;
            }
            if display < piece.display.end {
                return if piece.source.len() == piece.display.len() {
                    piece.source.start + display - piece.display.start
                } else {
                    piece.source.end
                };
            }
        }
        self.source_len()
    }
}

/// A row on screen: a hard line, or one piece of it when it soft-wraps.
struct Row {
    /// Byte range in the text, without the trailing `\n`.
    range: Range<usize>,
    line_ix: usize,
    line_start: usize,
    /// Where the row begins within the unwrapped line.
    x: Pixels,
    y: Pixels,
    height: Pixels,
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
    lines: Vec<Line>,
    rows: Vec<Row>,
}

impl TextLayout {
    /// `lines` are the lines of `text`, or a placeholder when `text` is empty.
    pub fn new(text: SharedString, lines: Vec<Line>) -> Self {
        let mut rows: Vec<Row> = Vec::new();
        let mut line_start = 0;
        let mut y = px(0.);
        for (line_ix, line) in lines.iter().enumerate() {
            let mut start = line_start;
            let mut x = px(0.);
            let mut push_row = |range, x| {
                rows.push(Row {
                    range,
                    line_ix,
                    line_start,
                    x,
                    y,
                    height: line.row_height,
                });
                y += line.row_height;
            };
            for boundary in line.shaped.wrap_boundaries() {
                let glyph = &line.shaped.runs()[boundary.run_ix].glyphs[boundary.glyph_ix];
                let end = line_start + line.to_source(glyph.index);
                push_row(start..end, x);
                start = end;
                x = glyph.position.x;
            }
            let end = line_start + line.source_len();
            push_row(start..end, x);
            line_start = end + 1;
        }
        if text.is_empty() {
            rows.truncate(1);
        }
        Self { text, lines, rows }
    }

    pub fn height(&self) -> Pixels {
        self.rows.last().map_or(px(0.), |row| row.y + row.height)
    }

    #[cfg(test)]
    pub fn displayed_text(&self) -> String {
        let lines: Vec<&str> = self.lines.iter().map(|line| &*line.shaped.text).collect();
        lines.join("\n")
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
        let line = &self.lines[row.line_ix];
        let index = line.to_display(offset - row.line_start);
        line.shaped.unwrapped_layout.x_for_index(index) - row.x
    }

    pub fn caret_position(&self, caret: Caret) -> Point<Pixels> {
        let row_ix = self.row_for_caret(caret);
        point(self.x_in_row(row_ix, caret.offset), self.rows[row_ix].y)
    }

    pub fn caret_height(&self, caret: Caret) -> Pixels {
        self.rows[self.row_for_caret(caret)].height
    }

    pub fn caret_in_row(&self, row_ix: usize, x: Pixels) -> Caret {
        let row = &self.rows[row_ix];
        let source_line = &self.lines[row.line_ix];
        let line = &source_line.shaped.unwrapped_layout;
        let x = x.max(px(0.)) + row.x;
        let mut index = line.closest_index_for_x(x);
        // gpui resolves every x past the start of a line's last glyph to the end of the line.
        if index == line.len
            && let Some(glyph) = line.runs.last().and_then(|run| run.glyphs.last())
            && x < (glyph.position.x + line.width) / 2.
        {
            index = glyph.index;
        }
        let offset = row.line_start + source_line.to_source(index);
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
        let row_ix = self
            .rows
            .partition_point(|row| row.y + row.height <= position.y);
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
                bounds.push(Bounds::new(point(x, row.y), size(width, row.height)));
            }
        }
        bounds
    }

    pub fn paint(&self, mut origin: Point<Pixels>, window: &mut Window, cx: &mut App) {
        for line in &self.lines {
            line.shaped
                .paint(origin, line.row_height, TextAlign::Left, None, window, cx)
                .unwrap();
            origin.y += line.shaped.size(line.row_height).height;
        }
    }
}
