//! A command row whose name column joins names with commas is one command
//! with aliases. `docs/shapes.md` S-282, `corpus/dbmate/2.38.2`.

use super::*;

/// A command row's name column of comma-joined names, `rollback, down` or
/// `a, b, c`: the first name is the command, the others its aliases. The
/// last name may be followed by operand placeholders. `None` unless there
/// is a comma, a description and command-shaped names throughout (a wrapped
/// word list such as npm's `view, whoami` has no description). See docs/shapes.md S-282.
pub(super) fn aliased_command_names<'a>(
    row: &'a str,
    desc: &str,
) -> Option<(&'a str, Vec<&'a str>, Option<&'a str>)> {
    if !row.contains(',') || desc.trim().is_empty() {
        return None;
    }
    let mut names: Vec<&str> = row.split(',').map(str::trim).collect();
    let last = names.pop()?;
    let (last, operands) = match last.split_once(char::is_whitespace) {
        Some((word, rest)) => (word, Some(rest.trim())),
        None => (last, None),
    };
    names.push(last);
    if !names.iter().all(|n| is_command_name_shaped(n)) {
        return None;
    }
    if operands.is_some_and(|o| !looks_like_operand_placeholder_run(o)) {
        return None;
    }
    let first = names.remove(0);
    Some((first, names, operands))
}

/// True when `rest` is nothing but argument placeholders: uppercase
/// metavariables (`UNIT`, `PATTERN`), optionally bracketed (`[UNIT...]`),
/// `...`-repeated, `|`-alternated (`PATTERN...|PID...`), or
/// `NAME=VALUE`-shaped (`PROPERTY=VALUE...`) — one or more words, every one
/// of them uppercase-led. An ordinary dropped description reads nothing
/// like this: real prose carries at least one lowercase word and fails
/// here immediately, so this never launders the single-space-description-
/// column defect into a fabricated operand. See docs/shapes.md S-129.
pub(super) fn looks_like_operand_placeholder_run(rest: &str) -> bool {
    let cleaned: String = rest
        .chars()
        .map(|c| {
            if matches!(c, '[' | ']' | '.' | '|') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let mut any = false;
    for word in cleaned.split_whitespace().flat_map(|w| w.split('=')) {
        if word.is_empty() {
            continue;
        }
        any = true;
        let mut chars = word.chars();
        match chars.next() {
            Some(c) if c.is_ascii_uppercase() => {}
            _ => return false,
        }
        if !chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') {
            return false;
        }
    }
    any
}
