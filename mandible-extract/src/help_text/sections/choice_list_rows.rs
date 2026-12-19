//! A colon-introduced choice list under a placeholder row (Xvfb's
//! `+extension`/`-extension` pair and its "run-time enabled/disabled"
//! sentence) becomes that placeholder's own `choices`, shared by both
//! halves of a `+word`/`-word` pair, never folded into a description. See
//! docs/shapes.md S-168.

use super::flag_rows::{FlagRowEntry, FlagsBlockRow, MIN_NESTED_TABLE_ROWS};
use super::*;

/// True when a continuation line is a colon-terminated sentence that
/// introduces a list below it, and is not itself flag-shaped. [`mark`]
/// trusts it only once enough [`looks_like_item`] rows follow.
pub(super) fn looks_like_introducer(text: &str) -> bool {
    let trimmed = text.trim();
    let Some(body) = trimmed.strip_suffix(':') else {
        return false;
    };
    let body = body.trim();
    !body.is_empty() && !looks_like_flag_start(body) && !looks_like_bracket_flag_row(body)
}

/// True when a continuation line is one list item: at most six bare,
/// hyphen-joined words with no sentence punctuation and no column gap.
/// A gap marks a described sub-row (S-015), which is no plain item.
fn looks_like_item(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() || find_multi_space_gap(trimmed).is_some() {
        return false;
    }
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    words.len() <= 6
        && words
            .iter()
            .all(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
}

/// `rows` indices that belong to a colon-introduced choice list: the
/// introducer row and every item row beneath it, at least
/// [`MIN_NESTED_TABLE_ROWS`] of them.
pub(super) fn mark(rows: &[FlagsBlockRow<'_>]) -> Vec<bool> {
    let mut marks = vec![false; rows.len()];
    let mut i = 0;
    while i < rows.len() {
        if let FlagsBlockRow::Continuation(text, _) = rows[i] {
            if looks_like_introducer(text) {
                let mut j = i + 1;
                while let Some(FlagsBlockRow::Continuation(item, _)) = rows.get(j) {
                    if !looks_like_item(item) {
                        break;
                    }
                    j += 1;
                }
                if j - (i + 1) >= MIN_NESTED_TABLE_ROWS {
                    for mark in &mut marks[i..j] {
                        *mark = true;
                    }
                    i = j;
                    continue;
                }
            }
        }
        i += 1;
    }
    marks
}

/// The bare word right after a row's own leading `+`/`-` sigil — used only
/// to confirm a `+word`/`-word` pair share the same base word before a
/// colon-introduced choice list (S-168) is propagated from one half to
/// the other. `None` when the spec's first token carries neither sigil.
fn spec_word_after_sigil(spec: &str) -> Option<&str> {
    let token = spec.split_whitespace().next()?;
    let word = token
        .strip_prefix('+')
        .or_else(|| token.strip_prefix('-'))?;
    (!word.is_empty()).then_some(word)
}

/// A list item beneath a colon-introduced introducer: the introducer line
/// itself never becomes a choice or a description fragment; each item
/// becomes a bare choice on the entry above, and, when that entry is one
/// half of a `+word`/`-word` pair (S-163), on its sibling too.
pub(super) fn add_item(entries: &mut [FlagRowEntry], is_plus_sigil: &[bool], text: &str) {
    if looks_like_introducer(text) {
        return;
    }
    let name = text.trim().to_string();
    if let Some(last) = entries.last_mut() {
        if !last.2.iter().any(|(n, _)| n == &name) {
            last.2.push((name.clone(), None));
        }
    }
    // The sibling half of a pair sits exactly one entry back, tagged in
    // `is_plus_sigil`, and never when this entry isn't paired at all.
    if entries.len() >= 2 {
        let sibling_idx = entries.len() - 2;
        let paired = is_plus_sigil.get(sibling_idx).copied().unwrap_or(false)
            && spec_word_after_sigil(&entries[sibling_idx].0)
                == spec_word_after_sigil(&entries[entries.len() - 1].0);
        if paired && !entries[sibling_idx].2.iter().any(|(n, _)| n == &name) {
            entries[sibling_idx].2.push((name, None));
        }
    }
}
