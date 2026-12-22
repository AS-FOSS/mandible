//! [S-156] A flag description that ends in a labelled run of literal
//! values (`available formats: a, b, c`) names that flag's `choices`.
//! See docs/shapes.md S-156, corpus/grub-mkimage/2.12, corpus/dpkg-deb.

use mandible_core::{Choice, Entity, Text};

const MIN_MEMBERS: usize = 3;
const FIXED_LABELS: [&str; 3] = ["possible values:", "valid values:", "one of:"];

/// A labelled list ending a description: where its label starts and ends,
/// and the fewest members that make it a list.
type Label = (usize, usize, usize);

/// The last list label in `lower`: a fixed label, `available <word>:` or
/// `allowed <word>:`. The last of these announces two values or more.
fn last_label(lower: &str) -> Option<Label> {
    let mut best: Option<Label> = None;
    for label in FIXED_LABELS {
        if let Some(at) = lower.rfind(label) {
            best = best.max(Some((at, at + label.len(), MIN_MEMBERS)));
        }
    }
    for (opener, min) in [("available ", MIN_MEMBERS), ("allowed ", 2)] {
        for (at, _) in lower.match_indices(opener) {
            let rest = &lower[at + opener.len()..];
            let Some((word, _)) = rest.split_once(':') else {
                continue;
            };
            if !word.is_empty() && word.chars().all(|c| c.is_ascii_alphabetic()) {
                best = best.max(Some((at, at + opener.len() + word.len() + 1, min)));
            }
        }
    }
    best
}

fn is_member(token: &str) -> bool {
    let mut chars = token.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_.+-".contains(c))
}

/// One list member. Where `marks` holds (after `allowed <word>:`), a
/// `(default)` mark it carries is its text.
fn member(item: &str, marks: bool) -> Option<Choice> {
    let (name, mark) = match item.strip_suffix(" (default)").filter(|_| marks) {
        Some(name) => (name.trim_end(), Some("(default)")),
        None => (item, None),
    };
    is_member(name).then(|| match mark {
        Some(mark) => Choice {
            name: name.to_string(),
            description: Some(Text::sanitize(mark)),
        },
        None => Choice::bare(name),
    })
}

/// The description with its list removed, and the list's members, when
/// `desc` ends in a labelled run of literal values.
fn split_tail(desc: &str) -> Option<(String, Vec<Choice>)> {
    let lower = desc.to_ascii_lowercase();
    let (start, end, min) = last_label(&lower)?;
    let tail = desc[end..].trim().trim_end_matches('.');
    // Only `allowed <word>:` asks for fewer members.
    let marks = min < MIN_MEMBERS;
    let members: Vec<Choice> = tail
        .split(',')
        .map(|item| member(item.trim(), marks))
        .collect::<Option<_>>()?;
    if members.len() < min {
        return None;
    }
    let head = desc[..start]
        .trim_end()
        .trim_end_matches([';', ','])
        .trim_end();
    Some((head.to_string(), members))
}

/// Move the trailing value list of each flag's description into its
/// `choices`, for a flag that has none yet.
pub(super) fn attach_description_tail_choices(flags: &mut [Entity]) {
    for flag in flags {
        if !flag.choices.is_empty() {
            continue;
        }
        let Some(desc) = flag.description.as_ref() else {
            continue;
        };
        let Some((head, members)) = split_tail(desc.as_str()) else {
            continue;
        };
        if head.is_empty() {
            continue;
        }
        flag.description = Some(Text::sanitize(&head));
        flag.choices = members;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_labelled_run_to_the_end_is_split() {
        let (head, m) =
            split_tail("generate an image in FORMAT available formats: a-b, c, d.").unwrap();
        assert_eq!(head, "generate an image in FORMAT");
        assert_eq!(
            m.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
            ["a-b", "c", "d"]
        );
    }

    #[test]
    fn prose_after_the_list_or_a_short_list_is_left() {
        assert!(split_tail("one of: a, b").is_none());
        assert!(split_tail("valid values: a, b, c and then more").is_none());
        assert!(split_tail("valid values: a, B, c").is_none());
        assert!(split_tail("no label: a, b, c").is_none());
    }
}
