//! Operands a synopsis writes in lowercase after its flag groups
//! (`[-c cipher] source ... target`).

use super::usage::{cut_before_description_gap, group_synopsis_tokens};
use super::*;
use crate::help_text::sections::entry::COMMAND_PLACEHOLDER_WORDS;

/// The trailing lowercase operands of a primary synopsis. Every word ahead
/// of them is a `[-...]` group, and one of those names its value in
/// lowercase. Anything else in the tail refuses the whole line.
/// `corpus/scp/9.6p1`, docs/shapes.md S-297.
pub(super) fn lowercase_operands(
    usage_lines: &[String],
    primary_lines: &std::collections::HashSet<usize>,
) -> Vec<Entity> {
    let synopsis = usage_lines
        .iter()
        .enumerate()
        .filter(|(i, _)| primary_lines.contains(i))
        .map(|(_, l)| cut_before_description_gap(l.trim()))
        .collect::<Vec<_>>()
        .join(" ");
    let Some(rest) = strip_usage_label(&synopsis) else {
        return Vec::new();
    };
    let groups = group_synopsis_tokens(rest);
    let flags: Vec<&str> = groups
        .iter()
        .skip(1)
        .map_while(|g| flag_group_body(g))
        .collect();
    if !flags.iter().any(|f| names_lowercase_value(f)) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for group in groups.iter().skip(1 + flags.len()) {
        if !read_operands(group, false, &mut out) {
            return Vec::new();
        }
    }
    // A first word that names a command table is a dispatcher, not an operand.
    if out
        .first()
        .is_some_and(|p| COMMAND_PLACEHOLDER_WORDS.contains(&p.primary_name()))
    {
        return Vec::new();
    }
    out
}

fn strip_usage_label(s: &str) -> Option<&str> {
    let head = s.get(..6)?;
    head.eq_ignore_ascii_case("usage:")
        .then(|| s.get(6..))
        .flatten()
}

fn flag_group_body(group: &str) -> Option<&str> {
    let body = group.strip_prefix('[')?.strip_suffix(']')?;
    body.starts_with('-').then_some(body)
}

/// `-c cipher`: a flag, then a value named in lowercase. A brace list
/// (`{c,java}`) names no placeholder and does not count.
fn names_lowercase_value(body: &str) -> bool {
    let mut words = body.split_whitespace().skip(1);
    words.next().is_some_and(|v| {
        v.starts_with(|c: char| c.is_ascii_lowercase() || c == '[')
            && !v.chars().any(|c| c.is_ascii_uppercase())
    })
}

/// Read one tail group (`destination`, `...`, `[command [argument ...]]`)
/// onto `out`. False when the group holds anything but lowercase words,
/// ellipses and nested brackets.
fn read_operands(group: &str, optional: bool, out: &mut Vec<Entity>) -> bool {
    if let Some(body) = group.strip_prefix('[').and_then(|g| g.strip_suffix(']')) {
        return group_synopsis_tokens(body)
            .iter()
            .all(|g| read_operands(g, true, out));
    }
    let word = group.trim_end_matches('.');
    let repeats = group.len() - word.len() >= 2;
    if word.is_empty() {
        return repeats && out.last_mut().map(|p| p.repeatable = true).is_some();
    }
    let lowercase = word.starts_with(|c: char| c.is_ascii_lowercase())
        && word
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
    if !lowercase || is_option_list_placeholder(word) || group.len() - word.len() == 1 {
        return false;
    }
    if !out.iter().any(|p| p.primary_name() == word) {
        let mut operand =
            Entity::positional(word.to_string(), Provenance::single(Source::HelpText));
        operand.required = !optional;
        operand.repeatable = repeats;
        out.push(operand);
    }
    true
}
