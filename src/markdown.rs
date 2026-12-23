//! Splits a line into the Markdown this app renders: headings, bullets and bold.
//! Numbered lists look the same as their source, so `parse` leaves them as text.
use std::ops::Range;

/// Columns per list level. Four nests under both `- ` and `1. ` in standard Markdown.
const INDENT_WIDTH: usize = 4;

#[derive(Clone, Copy, PartialEq)]
pub enum SpanKind {
    Text,
    /// The `# ` of a heading.
    HeadingMarker,
    /// The `- ` of a list item.
    Bullet,
    /// The `**` that starts bold text.
    Opening,
    /// The `**` that ends bold text.
    Closing,
}

pub struct Span {
    /// Byte range in the line.
    pub range: Range<usize>,
    pub kind: SpanKind,
    pub bold: bool,
}

pub struct ParsedLine {
    /// 1 to 6, or `None` outside headings.
    pub heading: Option<usize>,
    /// Cover the whole line in order, without gaps.
    pub spans: Vec<Span>,
}

pub fn parse(line: &str) -> ParsedLine {
    let mut spans = Vec::new();
    let mut push = |range: Range<usize>, kind, bold| {
        if !range.is_empty() {
            spans.push(Span { range, kind, bold });
        }
    };

    let heading = heading_level(line);
    let mut position = 0;
    if let Some(level) = heading {
        position = level + 1;
        push(0..position, SpanKind::HeadingMarker, false);
    } else if let Some(bullet) = bullet(line) {
        position = bullet.end;
        push(0..bullet.start, SpanKind::Text, false);
        push(bullet, SpanKind::Bullet, false);
    }

    let mut depth = 0;
    for marker in bold_markers(line, position) {
        push(position..marker.range.start, SpanKind::Text, depth > 0);
        position = marker.range.end;
        match marker.kind {
            SpanKind::Opening => depth += 1,
            _ => depth -= 1,
        }
        push(marker.range, marker.kind, depth > 0);
    }
    push(position..line.len(), SpanKind::Text, false);
    ParsedLine { heading, spans }
}

fn heading_level(line: &str) -> Option<usize> {
    let text = line.trim_start_matches('#');
    let level = line.len() - text.len();
    let is_heading = (1..=6).contains(&level) && text.starts_with(' ') && !text.trim().is_empty();
    is_heading.then_some(level)
}

fn bullet(line: &str) -> Option<Range<usize>> {
    let text = line.trim_start_matches([' ', '\t']);
    let start = line.len() - text.len();
    ["- ", "* ", "+ "]
        .iter()
        .any(|marker| text.starts_with(marker))
        .then_some(start..start + 2)
}

pub struct ListPrefix {
    /// Length of the indentation and marker, such as `  - ` or `1. `.
    pub len: usize,
    /// What the next item starts with.
    pub next: String,
}

pub fn list_prefix(line: &str) -> Option<ListPrefix> {
    if let Some(bullet) = bullet(line) {
        return Some(ListPrefix {
            len: bullet.end,
            next: line[..bullet.end].to_owned(),
        });
    }
    let text = line.trim_start_matches([' ', '\t']);
    let indent = &line[..line.len() - text.len()];
    let after_number = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let digits = &text[..text.len() - after_number.len()];
    let marker = [". ", ") "]
        .into_iter()
        .find(|marker| after_number.starts_with(marker))?;
    let next_number = digits.parse::<u32>().ok()?.checked_add(1)?;
    Some(ListPrefix {
        len: indent.len() + digits.len() + marker.len(),
        next: format!("{indent}{next_number}{marker}"),
    })
}

#[derive(Clone, Copy, PartialEq)]
pub enum Shift {
    Indent,
    Outdent,
}

/// The indentation and marker of the list item `line` once moved by one level, or `None` when it
/// cannot move. A numbered item continues the list it joins at the end of `above`, or starts at 1.
pub fn shifted_prefix(above: &str, line: &str, shift: Shift) -> Option<String> {
    let prefix = list_prefix(line)?;
    let (old_width, marker) = split_indent(&line[..prefix.len]);
    let width = match shift {
        Shift::Indent => old_width + INDENT_WIDTH,
        Shift::Outdent if old_width == 0 => return None,
        Shift::Outdent => old_width.saturating_sub(INDENT_WIDTH),
    };
    let indent = " ".repeat(width);
    let separator = marker.trim_start_matches(|c: char| c.is_ascii_digit());
    if separator == marker {
        return Some(indent + marker);
    }
    let sibling = above
        .lines()
        .rev()
        .map_while(list_prefix)
        .map(|item| {
            let (width, next) = split_indent(&item.next);
            (width, next.to_owned())
        })
        .find(|(item_width, _)| *item_width <= width)
        .filter(|(item_width, next)| {
            *item_width == width
                && next.starts_with(|c: char| c.is_ascii_digit())
                && next.ends_with(separator)
        });
    let marker = sibling.map_or_else(|| format!("1{separator}"), |(_, next)| next);
    Some(indent + &marker)
}

/// The width of the indentation in columns, and the text after it.
fn split_indent(line: &str) -> (usize, &str) {
    let text = line.trim_start_matches([' ', '\t']);
    let indent = &line[..line.len() - text.len()];
    let width = indent
        .chars()
        .map(|c| if c == '\t' { INDENT_WIDTH } else { 1 })
        .sum();
    (width, text)
}

struct Marker {
    range: Range<usize>,
    kind: SpanKind,
}

/// Consecutive `*` or `_`.
struct Delimiters {
    char: char,
    /// The part not yet used by a marker.
    range: Range<usize>,
    can_open: bool,
    can_close: bool,
}

/// Pairs each closing `**` or `__` with the nearest opening one, like CommonMark, except that
/// punctuation next to `**` does not matter. That rule assumes spaces between words, so it
/// breaks text like `**中文。**中文`.
fn bold_markers(line: &str, start: usize) -> Vec<Marker> {
    let mut markers = Vec::new();
    let mut openers: Vec<Delimiters> = Vec::new();
    for mut closer in delimiters(line, start) {
        while closer.can_close && closer.range.len() >= 2 {
            let Some(opener_ix) = openers
                .iter()
                .rposition(|opener| opener.char == closer.char)
            else {
                break;
            };
            openers.truncate(opener_ix + 1);
            let opener = &mut openers[opener_ix];
            opener.range.end -= 2;
            markers.push(Marker {
                range: opener.range.end..opener.range.end + 2,
                kind: SpanKind::Opening,
            });
            markers.push(Marker {
                range: closer.range.start..closer.range.start + 2,
                kind: SpanKind::Closing,
            });
            closer.range.start += 2;
            if opener.range.len() < 2 {
                openers.pop();
            }
        }
        if closer.can_open && closer.range.len() >= 2 {
            openers.push(closer);
        }
    }
    markers.sort_by_key(|marker| marker.range.start);
    markers
}

fn delimiters(line: &str, start: usize) -> Vec<Delimiters> {
    let mut found = Vec::new();
    let mut position = start;
    while let Some(offset) = line[position..].find(['*', '_']) {
        let start = position + offset;
        let char = if line[start..].starts_with('*') {
            '*'
        } else {
            '_'
        };
        let end = line.len() - line[start..].trim_start_matches(char).len();
        let before = line[..start].chars().next_back();
        let after = line[end..].chars().next();
        let is_text = |c: Option<char>| c.is_some_and(|c| !c.is_whitespace());
        // `__` inside a word, as in my__name, is just text.
        let splits_word = |c: Option<char>| char == '_' && c.is_some_and(char::is_alphanumeric);
        found.push(Delimiters {
            char,
            range: start..end,
            can_open: is_text(after) && !splits_word(before),
            can_close: is_text(before) && !splits_word(after),
        });
        position = end;
    }
    found
}
