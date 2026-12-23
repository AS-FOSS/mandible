//! A left-edge paragraph after a blank line that no flag owns is text about
//! the tool, not values of the flag above it. When the fallback would hang
//! its rows on the last flag as choices, they join the node description as
//! written instead. `docs/shapes.md` S-285, `corpus/kernel-install/255`.
//! A `$1 label:` list right under the block's unfinished last sentence goes
//! with it (`corpus/pngfix/1.6.43`).

use super::*;

/// [`emit_choices`] for a bare block, except that an unowned block under a
/// left-edge heading that follows a blank line becomes description text.
pub(super) fn emit_choices_or_footer(
    heading: &str,
    heading_at: (usize, usize),
    lines: &[&str],
    (start, end): (usize, usize),
    entries: Vec<(&str, String)>,
    out: &mut ParsedHelp,
) -> ((usize, usize), usize) {
    let (indent, idx) = heading_at;
    let after_blank = idx > 0 && lines.get(idx - 1).is_some_and(|l| l.trim().is_empty());
    let eligible = indent == 0
        && after_blank
        && !out.flags.is_empty()
        && find_owning_flag_index(heading, &out.flags).is_none();
    let before = out.flags.last().map_or(0, |f| f.choices.len());
    let counts = emit_choices(heading, entries, out);
    if !eligible {
        return (counts, end);
    }
    let Some(last) = out.flags.last_mut() else {
        return (counts, end);
    };
    if last.choices.len() == before {
        return (counts, end);
    }
    last.choices.truncate(before);
    let body = indented_block(&lines[start..end]);
    let mut text = format!("{}\n{body}", heading.trim());
    let until = numbered_field_list_end(lines, end).unwrap_or(end);
    if until > end {
        let list = lines[end..until].join("\n");
        text = format!("{text}\n\n{}", list.trim_end());
    }
    out.description = Some(match out.description.take() {
        Some(d) => format!("{d}\n\n{text}"),
        None => text,
    });
    (counts, until)
}

/// `block` moved two columns in from the left margin, its blank lines kept.
pub(super) fn indented_block(block: &[&str]) -> String {
    let floor = block
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| leading_whitespace(l))
        .min()
        .unwrap_or(0);
    let rows: Vec<String> = block
        .iter()
        .map(|l| match l.trim() {
            "" => String::new(),
            row => format!("  {}{row}", " ".repeat(leading_whitespace(l) - floor)),
        })
        .collect();
    rows.join("\n").trim_matches('\n').to_string()
}

/// The end of a `$1 label:` … list opening at `lines[at]`, after a blank
/// line and a sentence left without its full stop.
fn numbered_field_list_end(lines: &[&str], at: usize) -> Option<usize> {
    let before = lines[..at].iter().rev().find(|l| !l.trim().is_empty())?;
    if before.trim_end().ends_with('.') || !lines.get(at.checked_sub(1)?)?.trim().is_empty() {
        return None;
    }
    let numbered = |l: &str| {
        l.strip_prefix('$').is_some_and(|rest| {
            rest.starts_with(|c: char| c.is_ascii_digit()) && rest.contains(':')
        })
    };
    if !lines.get(at).is_some_and(|l| numbered(l)) {
        return None;
    }
    let len = lines[at..]
        .iter()
        .take_while(|l| l.trim().is_empty() || leading_whitespace(l) > 0 || numbered(l))
        .count();
    Some(at + len)
}
