//! Which of a description's line breaks are the help's wrapping and which
//! are its structure (spec §4.1's prose tier).

use super::{collapse_spaces, is_example_row, leading_spaces};

/// How far a preserved structural line may be indented, in columns,
/// relative to the text's own margin.
///
/// The relative indent is what carries "this row sits under that one", and
/// a couple of levels of it is all any `--help` text expresses. The number
/// is a bound on the damage a pathological source can do, not a style
/// choice: a tool that documents a description inside a 30-column table
/// would otherwise hand the detail pane a 30-column indent to honour, and
/// at the pane's real width (41 columns in a 90-column terminal, spec
/// §9.3) that leaves a description no room to be read in. Deeper source
/// indentation is clamped to this, so nesting still reads as nesting and
/// the prose keeps its width.
const MAX_STRUCTURAL_INDENT: usize = 8;

/// Past the text's margin, a line is continued only once it and the next
/// line's first word are longer than this: a shorter line was ended on
/// purpose.
const WRAP_COLUMNS: usize = 60;

/// The line above the one being read.
struct Above {
    indent: usize,
    /// Whether the next line may continue it.
    flows: bool,
    /// It ends on the `|` of a synopsis alternative.
    alternates: bool,
}

/// Reflow each paragraph, keeping the structure its author marked and
/// unwrapping everything else.
///
/// A `--help` description is two kinds of text at once. Prose is
/// hard-wrapped to whatever width the tool's author happened to write for;
/// the pane re-wraps it to its own width, so those breaks are noise. But a
/// bullet list, a table, an indented block and an example invocation are
/// deliberate: `grep --help`'s
///
/// ```text
/// Search for PATTERNS in each FILE.
/// Example: grep -i 'hello world' menu.h main.c
/// PATTERNS can contain multiple patterns separated by newlines.
/// ```
///
/// has all three lines at column 0 with no blank line anywhere.
///
/// So each line is judged on its own. It keeps its break when it is a row
/// ([`is_row`]) or an example invocation ([`is_example_row`]), or when it
/// is indented under a row or a line ending in `:`. Any other line joins
/// the flowing line above it at the same indent; indented past the text's
/// margin, it joins only a line long enough to have been wrapped
/// ([`WRAP_COLUMNS`]) and never when it opens with a dash or other symbol.
///
/// Indents are kept relative to the margin of the whole text (clamped to
/// [`MAX_STRUCTURAL_INDENT`]), so a paragraph indented under another stays
/// indented. Paragraph breaks survive and runs of blank lines collapse to
/// one.
pub(super) fn reflow_structured(input: &str) -> String {
    let margin = input
        .split('\n')
        .filter(|l| !l.trim().is_empty())
        .map(leading_spaces)
        .min()
        .unwrap_or_default();

    let mut paragraphs: Vec<String> = Vec::new();
    // Each entry is one logical line: its indent past the margin, and its
    // whitespace-collapsed content.
    let mut logical: Vec<(usize, String)> = Vec::new();
    let mut above: Option<Above> = None;
    // The indent of the row or `:` line whose deeper block is being read.
    let mut opener: Option<usize> = None;
    let mut lines = input.split('\n').peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            end_paragraph(&mut paragraphs, &mut logical);
            above = None;
            continue;
        }
        let indent = leading_spaces(line);
        if opener.is_some_and(|o| indent <= o) {
            opener = None;
        }
        let mut content = collapse_spaces(trimmed);
        let relative = indent.saturating_sub(margin);
        let row = is_row(trimmed, &content);
        // The gap is what a second pass reads the row by, so it stays
        // wherever a neighbour could otherwise join the row.
        let neighboured = above.as_ref().is_some_and(|a| a.indent == indent)
            || lines
                .peek()
                .is_some_and(|next| !next.trim().is_empty() && leading_spaces(next) >= indent);
        if opener.is_none() && neighboured && has_column_gap(trimmed) {
            content = keep_column_gaps(trimmed);
        }
        let own = row || is_example_row(&content) || opener.is_some();
        let first_word = content.split(' ').next().unwrap_or_default();
        // Measured on the logical line, not the printed one, so a second
        // pass over the result reaches the same answer.
        let long_enough = logical.last().is_some_and(|(at, last)| {
            at + last.chars().count() + 1 + first_word.chars().count() > WRAP_COLUMNS
        });
        let joins = !own
            && above.as_ref().is_some_and(|a| {
                a.flows
                    && a.indent == indent
                    && (relative == 0
                        || (!a.alternates && opens_like_prose(&content) && long_enough))
            });
        if row || content.ends_with(':') {
            opener = opener.or(Some(indent));
        }
        above = Some(Above {
            indent,
            flows: !own,
            alternates: content.ends_with('|'),
        });
        match logical.last_mut() {
            Some((_, last)) if joins => {
                last.push(' ');
                last.push_str(&content);
            }
            _ => logical.push((relative.min(MAX_STRUCTURAL_INDENT), content)),
        }
    }
    end_paragraph(&mut paragraphs, &mut logical);
    paragraphs.join("\n\n")
}

/// Moves the logical lines read so far into `paragraphs` as one paragraph.
fn end_paragraph(paragraphs: &mut Vec<String>, logical: &mut Vec<(usize, String)>) {
    if logical.is_empty() {
        return;
    }
    let lines: Vec<String> = logical
        .drain(..)
        .map(|(indent, content)| format!("{}{content}", " ".repeat(indent)))
        .collect();
    paragraphs.push(lines.join("\n"));
}

/// A row of a list or table: a bullet, a numbered or `$N` label, or two
/// cells apart by a column gap. `printed` is the trimmed line as printed,
/// `content` the same line with its spaces collapsed.
fn is_row(printed: &str, content: &str) -> bool {
    is_list_row(content) || is_numbered_label(content) || has_column_gap(printed)
}

/// A bullet (`- `, `* `, `+ `, `• `) or an enumerator (`1. `, `1) `).
/// Shape only: the marker and the space after it, never a word.
fn is_list_row(line: &str) -> bool {
    for marker in ["- ", "* ", "+ ", "\u{2022} "] {
        if line.starts_with(marker) {
            return true;
        }
    }
    for sep in [". ", ") "] {
        if let Some(at) = line.find(sep) {
            if at > 0 && line.as_bytes()[..at].iter().all(|b| b.is_ascii_digit()) {
                return true;
            }
        }
    }
    false
}

/// A label that is a number: `$1 chunk:`, `0x01:`, `2:`.
fn is_numbered_label(line: &str) -> bool {
    let mut words = line.split(' ');
    let first = words.next().unwrap_or_default();
    if first
        .strip_prefix('$')
        .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()))
    {
        return true;
    }
    first.strip_suffix(':').is_some_and(|n| {
        let hex = n.strip_prefix("0x");
        let digits = hex.unwrap_or(n);
        !digits.is_empty()
            && digits
                .chars()
                .all(|c| c.is_ascii_digit() || (hex.is_some() && c.is_ascii_hexdigit()))
    })
}

/// Whether a line opens with a word, a number, a quote or a parenthesis,
/// not with the dash, bracket or symbol of an option or a synopsis.
fn opens_like_prose(line: &str) -> bool {
    line.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '"' | '\'' | '`' | '('))
}

/// Two cells apart: three or more spaces between words, or two after a
/// lone first word. Two spaces elsewhere are a typing habit, and so are
/// any after a sentence or a colon.
fn has_column_gap(line: &str) -> bool {
    line.match_indices("  ").any(|(at, _)| {
        let before = &line[..at];
        let wide = line[at..].starts_with("   ");
        !ends_a_clause(before) && (wide || !before.trim_end().contains(' '))
    })
}

/// Whether `before` ends a sentence or a label, closing marks aside.
fn ends_a_clause(before: &str) -> bool {
    before
        .trim_end_matches(' ')
        .trim_end_matches([')', '"', '\''])
        .ends_with(['.', ':', '?', '!'])
}

/// `line` with each column gap kept as two spaces, so the row still reads
/// as one, and every other run of spaces as one.
fn keep_column_gaps(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut run = 0usize;
    for c in line.chars() {
        if c == ' ' {
            run += 1;
            continue;
        }
        if run > 0 && !out.is_empty() {
            let gap = run > 1 && !ends_a_clause(&out);
            out.push_str(if gap { "  " } else { " " });
        }
        run = 0;
        out.push(c);
    }
    out
}
