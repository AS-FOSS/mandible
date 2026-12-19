//! A left-edge paragraph after a blank line that no flag owns is text about
//! the tool, not values of the flag above it. When the fallback would hang
//! its rows on the last flag as choices, they join the node description as
//! written instead. `docs/shapes.md` S-283, `corpus/kernel-install/255`.

use super::*;

/// [`emit_choices`] for a bare block, except that an unowned block under a
/// left-edge heading that follows a blank line becomes description text.
pub(super) fn emit_choices_or_footer(
    heading: &str,
    heading_at: (usize, usize),
    lines: &[&str],
    block: &[&str],
    entries: Vec<(&str, String)>,
    out: &mut ParsedHelp,
) -> (usize, usize) {
    let (indent, idx) = heading_at;
    let after_blank = idx > 0 && lines.get(idx - 1).is_some_and(|l| l.trim().is_empty());
    let eligible = indent == 0
        && after_blank
        && !out.flags.is_empty()
        && find_owning_flag_index(heading, &out.flags).is_none();
    let before = out.flags.last().map_or(0, |f| f.choices.len());
    let counts = emit_choices(heading, entries, out);
    if !eligible {
        return counts;
    }
    let Some(last) = out.flags.last_mut() else {
        return counts;
    };
    if last.choices.len() == before {
        return counts;
    }
    last.choices.truncate(before);
    let rows: Vec<&str> = block
        .iter()
        .copied()
        .filter(|l| !l.trim().is_empty())
        .collect();
    let floor = rows
        .iter()
        .map(|l| leading_whitespace(l))
        .min()
        .unwrap_or(0);
    let body: Vec<String> = rows
        .iter()
        .map(|l| format!("  {}", l.get(floor..).unwrap_or(l).trim_end()))
        .collect();
    let text = format!("{}\n{}", heading.trim(), body.join("\n"));
    out.description = Some(match out.description.take() {
        Some(d) => format!("{d}\n\n{text}"),
        None => text,
    });
    counts
}
