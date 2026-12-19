//! Rows under an option head that list its values. A plural lowercase label
//! (`options:`, `statuses:`, `groups:`) that starts its own line, with a
//! comma list after it that may wrap, names the values. So does a run of
//! rows `1, anywhere:   text`, each a number, a word and its text. The rows
//! leave the description. See docs/shapes.md S-287 and S-288, and
//! corpus/strace/6.8.

use super::flag_rows::FlagsBlockRow;
use super::leading_whitespace;

/// One recovered value: its name, and its text when the row has one.
pub(super) type Value = (String, Option<String>);

/// What a marked row takes over: how many rows from it on, and the values.
pub(super) type Taken = (usize, Vec<Value>);

const MIN_LABELLED: usize = 3;
const MIN_TABLE_ROWS: usize = 2;

/// Append `values` to `into`, skipping a name it already holds.
pub(super) fn add(into: &mut Vec<Value>, values: Vec<Value>) {
    for value in values {
        if !into.iter().any(|(name, _)| *name == value.0) {
            into.push(value);
        }
    }
}

/// A plural lowercase label word: ends in `s`, not `ss`, `us` or `is`.
fn is_plural_label(label: &str) -> bool {
    label.len() > 2
        && label.chars().all(|c| c.is_ascii_lowercase())
        && label.ends_with('s')
        && !label.ends_with("ss")
        && !label.ends_with("us")
        && !label.ends_with("is")
}

/// A value written as a word: no space, and it opens with a letter, a digit
/// or a `%`.
fn is_value_word(word: &str) -> bool {
    let mut chars = word.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '%')
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-.+%/@".contains(c))
}

/// `name` or `name (text)`; the text without its parentheses.
fn one_value(piece: &str) -> Option<Value> {
    let piece = piece.trim();
    match piece.split_once(" (") {
        Some((name, rest)) => {
            let text = rest.strip_suffix(')')?.trim();
            (is_value_word(name) && !text.is_empty()).then(|| (name.to_string(), Some(text.into())))
        }
        None => is_value_word(piece).then(|| (piece.to_string(), None)),
    }
}

/// Split `text` at the commas outside parentheses.
fn pieces(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut from) = (0i32, 0);
    for (at, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&text[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }
    out.push(&text[from..]);
    out
}

/// The values one line of a list holds, or `None` when any part is prose.
/// A piece of words that all open with `%` is several values, since a tool
/// can forget the comma between them.
fn line_values(text: &str) -> Option<Vec<Value>> {
    let mut found = Vec::new();
    for piece in pieces(text) {
        let piece = piece.trim();
        if piece.is_empty() {
            continue;
        }
        let words: Vec<&str> = piece.split_whitespace().collect();
        if words.len() > 1 && words.iter().all(|w| w.starts_with('%')) {
            for word in words {
                found.push(one_value(word)?);
            }
        } else {
            found.push(one_value(piece)?);
        }
    }
    (!found.is_empty()).then_some(found)
}

/// The values after a `label:` and the list's own text, for a plural label.
fn label_and_list(text: &str) -> Option<&str> {
    let (label, list) = text.split_once(':')?;
    (is_plural_label(label) && !list.trim().is_empty()).then_some(list)
}

/// A labelled list starting at `at`: the rows it spans, and its values.
fn labelled_list(rows: &[FlagsBlockRow<'_>], at: usize) -> Option<Taken> {
    let FlagsBlockRow::Continuation(text, _) = rows[at] else {
        return None;
    };
    let mut last = label_and_list(text)?;
    let mut values = line_values(last)?;
    let mut len = 1;
    while let Some(FlagsBlockRow::Continuation(next, _)) = rows.get(at + len) {
        // A line goes on with the list after a comma, or when both lines
        // are one `name (text)` value each.
        let open = last.trim_end().ends_with(',');
        let each = one_value(last.trim().trim_end_matches(',')).is_some()
            && one_value(next.trim_end_matches(',')).is_some();
        let more = (open || each).then(|| line_values(next)).flatten();
        // A list left open by a comma that runs into prose is no list.
        if open && more.is_none() {
            return None;
        }
        let Some(more) = more else { break };
        values.extend(more);
        last = next;
        len += 1;
    }
    (values.len() >= MIN_LABELLED).then_some((len, values))
}

/// `1, anywhere:   text`: the value as printed without the colon, and the
/// text.
fn table_row(text: &str) -> Option<Value> {
    let (number, rest) = text.split_once(", ")?;
    let (word, text) = rest.split_once(':')?;
    let name_ok = !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_' || c == '-');
    (number.chars().all(|c| c.is_ascii_digit()) && !number.is_empty() && name_ok)
        .then(|| (format!("{number}, {word}"), Some(text.trim().to_string())))
}

/// A table of value rows starting at `at`, under an option head: each row's
/// text runs on over the deeper lines that follow it.
fn value_table(rows: &[FlagsBlockRow<'_>], at: usize) -> Option<Taken> {
    let head = at.checked_sub(1).map(|i| &rows[i])?;
    if matches!(head, FlagsBlockRow::Continuation(..)) {
        return None;
    }
    let FlagsBlockRow::Continuation(_, raw) = rows[at] else {
        return None;
    };
    let indent = leading_whitespace(raw);
    let mut values: Vec<Value> = Vec::new();
    let mut len = 0;
    while let Some(FlagsBlockRow::Continuation(text, raw)) = rows.get(at + len) {
        if let Some(value) = table_row(text).filter(|_| leading_whitespace(raw) == indent) {
            values.push(value);
        } else if leading_whitespace(raw) > indent && !values.is_empty() {
            let last = values.last_mut()?;
            let joined = last.1.take().map(|t| format!("{t} {text}"));
            last.1 = joined;
        } else {
            break;
        }
        len += 1;
    }
    (values.len() >= MIN_TABLE_ROWS).then_some((len, values))
}

/// The value lists and tables of one flags block, row by row.
pub(super) struct ValueRows {
    marks: Vec<Option<Taken>>,
    skip_to: usize,
}

impl ValueRows {
    /// Mark each row that opens a value list or a value table. Rows in
    /// `claimed` belong to another reading.
    pub(super) fn new(rows: &[FlagsBlockRow<'_>], claimed: &[bool]) -> ValueRows {
        let mut marks: Vec<Option<Taken>> = vec![None; rows.len()];
        let mut at = 0;
        while at < rows.len() {
            let taken = if claimed[at] {
                None
            } else {
                labelled_list(rows, at).or_else(|| value_table(rows, at))
            };
            let len = taken.as_ref().map_or(1, |(len, _)| *len);
            marks[at] = taken;
            at += len;
        }
        ValueRows { marks, skip_to: 0 }
    }

    /// True when row `at` is taken: its values go to `owner`, the entry
    /// above, and the rows it spans are skipped.
    pub(super) fn take(
        &mut self,
        at: usize,
        owner: Option<&mut (String, String, Vec<Value>)>,
    ) -> bool {
        if at < self.skip_to {
            return true;
        }
        let (Some((len, values)), Some(owner)) = (self.marks[at].take(), owner) else {
            return false;
        };
        add(&mut owner.2, values);
        self.skip_to = at + len;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plural_label_with_a_comma_list_is_values_and_prose_is_not() {
        let names = |t: &str| {
            line_values(label_and_list(t).unwrap())
                .map(|v| v.into_iter().map(|(n, _)| n).collect::<Vec<_>>())
        };
        assert_eq!(names("statuses: a, b, c").unwrap(), ["a", "b", "c"]);
        assert!(label_and_list("format: a, b, c").is_none());
        assert!(names("units: one of s, ms, us").is_none());
        assert_eq!(names("groups: %a %b, %c").unwrap(), ["%a", "%b", "%c"]);
    }

    #[test]
    fn a_number_word_row_keeps_both_as_the_value() {
        let (name, text) = table_row("2, waiting:    fatal signals").unwrap();
        assert_eq!(name, "2, waiting");
        assert_eq!(text.as_deref(), Some("fatal signals"));
        assert!(table_row("2 waiting: text").is_none());
    }
}
