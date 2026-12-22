//! Layout-driven parsing of `--help` output: the `Usage:` block, and
//! indentation-delimited sections (`Options:`, `Flags:`, git's headingless
//! command groups, ...). Recognized purely by layout — a column-0 line
//! followed by more-indented lines — never by specific heading text;
//! within a block, entries are flags or subcommands by whether they start
//! with `-` (spec §1).
//!
//! **Never invent subcommands (spec §7 Tier B, [M-10]).** Four binding
//! rules gate every bare-word block before it becomes subcommands:
//!
//! 1. The heading must be *recognized* (mentions "command(s)"/
//!    "subcommand(s)" as a whole word, or continues a run that started
//!    under one — git's own leading blurb, not its group headings).
//! 2. A line at the description column with nothing at the name column is
//!    a continuation, never a new row.
//! 3. A candidate name must match `^[a-z][a-z0-9_.-]*$`; failing entries
//!    are dropped, not emitted.
//! 4. An unrecognized block nested under a flag becomes that flag's
//!    [`mandible_core::Entity::choices`], not subcommands; with no owning
//!    flag either, it is dropped. See S-013.

use super::grammar::{
    bracket_flag_row_content, is_bare_flag_spelling, is_bare_flag_token, is_dash_underline_token,
    looks_like_bracket_flag_row, looks_like_flag_start, looks_like_paren_alternation_open,
    looks_like_stanza_head_flag, paren_alternation_member_content, paren_depth_delta,
    parse_bundled_shorts, parse_flag_alternation, parse_flag_spec, split_alternatives, FlagSpec,
};
use super::profile::{heading_matches_markers, FrameworkProfile};
use mandible_core::{
    is_command_name_shaped, is_literal_choice_value, strip_escapes, Choice, CommandNode, Dashes,
    Entity, EntityKind, OptionalJoin, Provenance, Source, Spelling, Text, ValueKind,
};

mod avoption;
mod backfill;
mod bnf_value_row;
mod bracket_rows;
mod builtin_usage;
mod bullet_values;
mod bullets;
mod caps_single_dash;
mod choice_list_rows;
mod command_aliases;
mod command_list_rows;
mod command_row_column;
mod command_sections;
mod description_choices;
mod emit;
mod entry;
mod example_command_line;
mod examples;
mod flag_row_column;
mod flag_rows;
pub(crate) mod foreign_form;
mod heading;
mod invocation_block;
mod key_value_text;
mod labelled_values;
mod later_usage_form;
mod layout;
mod lead_synopsis;
pub(crate) mod leading_operands;
mod left_edge_footer;
pub(crate) mod legend_rows;
mod multiword;
mod multiword_value_row;
mod nested_bracket_rows;
mod no_option_row;
mod one_space_row;
mod operand_group;
mod operand_rows;
mod or_choice_fold;
mod overstrike;
mod paren_flag_rows;
mod per_form;
mod plural_owner;
mod plus_minus;
mod positional_choices;
mod preamble;
mod production_commands;
mod punct_short;
mod repair;
mod root_prose;
mod rule_heading;
mod scan;
mod short_letter_word_family;
mod spelling;
mod spellings_documented_elsewhere;
mod syntax_legend;
#[cfg(test)]
mod test_support;
mod usage;
mod usage_alias_pair_then_valued_long;
mod usage_block_table;
mod usage_bracket_word_run;
mod usage_command_table;
mod usage_flag_alternation;
mod usage_flag_forms;
mod usage_form_prose;
mod usage_numbered_caps;
mod usage_optional_word;
mod usage_or_form;
mod usage_signs;
mod usage_tab_table;
mod usage_two_letter_group;
pub(crate) mod usage_verbs;
mod usage_word_flags;
mod valid_values_line;
mod value_form_row;
mod value_legend;
mod value_list_rows;
mod value_tail_row;
mod word_grid;
mod wrapped_flag_line;
mod wrapped_head;

use avoption::{
    is_avoption_row_text, is_avoptions_heading, recover_avoption_type_column, scan_avoption_section,
};
use backfill::*;
use bullets::*;
use description_choices::attach_description_tail_choices;
pub use emit::*;
pub use entry::*;
use flag_row_column::*;
use flag_rows::*;
pub use heading::*;
use invocation_block::{recover_invocation_block, scan_invocation_block};
use key_value_text::key_value_paragraphs;
pub use layout::*;
use multiword::*;
use no_option_row::take_no_option_row;
use operand_group::*;
use operand_rows::{describe_positionals_from_name_rows, fold_separator_row_into_operand};
use or_choice_fold::fold_or_joined_choice_rows;
use plural_owner::plural_owner_index;
use plus_minus::*;
use preamble::*;
use repair::*;
use scan::*;
use spelling::*;
#[cfg(test)]
use test_support::*;
use usage::*;
use usage_alias_pair_then_valued_long::split_alias_pair_then_valued_long;
use usage_block_table::*;
use usage_command_table::*;
use usage_form_prose::*;
pub use usage_optional_word::reconstruct_abbrev_word;
use usage_optional_word::scan_usage_optional_word_table;
use usage_signs::*;
use value_form_row::{
    choice_name_len, choices_sub_row_description, mark_sole_equals_rows, value_form_sub_row,
};
use word_grid::take_word_grid;
use wrapped_head::{
    block_column_offsets, block_reads_long_first, entry_row_lines, joined_head_entry,
};

/// Hard cap on distinct entries (subcommands, flags, or choices) accepted
/// from a single probe's output. Real `--help` output stays below it
/// (ffplay's full AVOptions help is 4806 flags). Defends against a
/// degenerate input: instmodsh's free-running REPL banner parsed into 58,663 duplicate "subcommands"
/// before this cap. Capping (and deduplicating) at the point of recovery,
/// rather than bounding cost after the fact, keeps one pathological tool
/// from slowing the whole pipeline. See S-072.
const MAX_RECOVERED_ENTRIES: usize = 8192;

/// Everything recovered from one `--help` invocation's output.
#[derive(Debug, Default)]
pub struct ParsedHelp {
    /// Leading prose before the `Usage:` line or the first section,
    /// if any (e.g. tar's "GNU 'tar' saves many files together...").
    pub description: Option<String>,
    /// The `Usage:` line(s), verbatim (joined).
    pub usage: Vec<String>,
    /// Positional placeholders pulled out of the usage line
    /// (`<value>`/`FILE`-shaped tokens not preceded by `-`).
    pub positionals: Vec<Entity>,
    /// Flags recovered from dash-led blocks.
    pub flags: Vec<Entity>,
    /// Modifier letters recovered from a modifier table — `ar`'s `[a]`,
    /// `[D]`, `[l <text> ]` rows (spec §7 Tier B, "Modifier tables"). See
    /// S-020.
    pub modifiers: Vec<Entity>,
    /// Environment variables recovered from a row under an explicitly
    /// labeled environment heading (spec §7 Tier B, "Environment
    /// sections"). Never scavenged from `ALL_CAPS` prose. See S-023.
    pub env_vars: Vec<Entity>,
    /// Worked examples under an `Example`/`Examples` heading, as printed:
    /// one entry per blank-line-separated paragraph, one string per line.
    pub examples: Vec<Vec<String>>,
    /// Subcommand stubs recovered from bare-word blocks under a
    /// recognized command heading (not yet extracted themselves —
    /// `children_filled: false`).
    pub subcommands: Vec<CommandNode>,
    /// Fraction of recognized entry lines the grammar fully understood,
    /// in `[0.0, 1.0]`.
    pub confidence: f32,
    /// True if at least one block yielded a name failing the candidate
    /// regex, or was dropped for lack of an owning heading/flag. Surfaced
    /// so `extract_node` can mark the node's provenance as a guess.
    pub saw_unattributable_content: bool,
    /// Flags recovered by `recover_stanza_head_leading_flag_value`
    /// specifically, mirrored here (also pushed into `flags`) so the
    /// usage-block scan's own dedup can tell "a leading-value recovery of
    /// this shape already named a different literal" apart from any other
    /// reason a spelling might already be present in `flags`, and relax
    /// only for that one shape. See docs/shapes.md S-147.
    leading_value_recoveries: Vec<Entity>,
    /// Names already accepted into `subcommands`, tracked alongside it so
    /// [`ParsedHelp::try_push_subcommand`] can reject duplicates in O(1)
    /// instead of an O(n) scan of `subcommands` per candidate (which would
    /// itself become O(n^2) on the exact degenerate input this whole cap
    /// exists for).
    subcommand_names_seen: std::collections::HashSet<String>,
}

impl ParsedHelp {
    /// Accept `node` into `subcommands` unless it's a duplicate name (an
    /// entry recovered twice, e.g. because a heading's block repeats
    /// verbatim in genuinely broken output) or the recovery cap has
    /// already been hit. Returns whether it was accepted.
    fn try_push_subcommand(&mut self, node: CommandNode) -> bool {
        if self.subcommands.len() >= MAX_RECOVERED_ENTRIES {
            return false;
        }
        if !self.subcommand_names_seen.insert(node.name.clone()) {
            return false;
        }
        self.subcommands.push(node);
        true
    }

    /// [`Self::try_push_subcommand`] for each of `nodes`, in order.
    fn push_subcommands(&mut self, nodes: Vec<CommandNode>) {
        for node in nodes {
            self.try_push_subcommand(node);
        }
    }
}

/// Minimum count of independently parsed flag rows a same-indent (or
/// deeper) block must produce before it is trusted as real structure over
/// worked-example prose. Shared by [`starts_attested_flag_section`] (a
/// headed block) and `heading::starts_attested_headingless_flag_block` (a
/// headingless one): both read this as the same evidence bar, just applied
/// to different shapes of the same question — "is this row run cheap for
/// an unrelated document to have produced, or does it need a real flag
/// table to explain it."
pub(super) const MIN_ATTESTED_SECTION_FLAGS: usize = 2;

/// Section headings that introduce worked examples or prose, not
/// structure — tar's `Examples:` block contains lines starting with the
/// bare word `tar`, which would otherwise look like a subcommand entry.
/// See S-071.
fn is_ignorable_heading(heading: &str) -> bool {
    // Deliberately not matching "see also": git's own command group
    // headings legitimately carry that phrase as a parenthetical aside.
    let lower = heading.to_lowercase();
    // "are equivalent" introduces worked invocation-line comparisons, the
    // same class as "example" — qemu's own "The following lines are
    // equivalent:" (docs/shapes.md S-166), whose indented rows repeat a
    // real flag's own spelling with a different value on each line and
    // would otherwise read as further, fabricated rows of that flag.
    lower.starts_with("example")
        || lower.contains("report bugs")
        || lower.contains("are equivalent")
}

/// True when `candidate` names a literal value distinct from every one of
/// `existing`'s entries — meant to be called only with `existing` set to
/// [`ParsedHelp::leading_value_recoveries`], never the whole document's
/// flags, so this only ever overrides a duplicate this same leading-value
/// shape produced. `lvchange`'s `-M|--persistent` is the case: a stanza
/// head names it `y`, an unrelated paren-alternation row names it `n`;
/// without this the row scan's own dedup would drop `n` outright,
/// replacing a value that used to render rather than letting both reach
/// `merge_entity_bucket`'s union. Refused when the matching recovery is a
/// plain boolean or carries an abbreviation-bracket spelling — narrower
/// scoping alone does not rule out a same-shape false positive from
/// another stanza head. See docs/shapes.md S-147.
fn usage_flag_names_a_new_literal_value(candidate: &Entity, existing: &[Entity]) -> bool {
    let Some(name) = candidate.value_name.as_deref() else {
        return false;
    };
    if !is_literal_choice_value(name) {
        return false;
    }
    let mut same_spelling = existing
        .iter()
        .filter(|f| flag_spelling_already_present(candidate, std::slice::from_ref(f)))
        .peekable();
    same_spelling.peek().is_some()
        && same_spelling.all(|f| {
            f.value_name.as_deref() != Some(name)
                && f.value_kind != ValueKind::None
                && !f.spellings.iter().any(|s| s.abbrev.is_some())
        })
}

/// True when `heading` positively names a section whose rows describe CLI
/// flags. Used only to leave an otherwise-contained examples/reporting
/// region at the *same* indentation — same-indent text inside a worked
/// example is ambiguous (`Input:` can govern flag-shaped sample data just
/// as `Options:` governs real flags), so both this vocabulary and a real
/// flag-block shape below are required before the boundary reopens. See
/// S-071.
fn names_flag_section(heading: &str) -> bool {
    if !is_section_heading_line(heading) {
        return false;
    }
    let lower = heading.to_lowercase();
    if lower.contains("example") {
        return false;
    }
    lower.split(|c: char| !c.is_alphanumeric()).any(|word| {
        matches!(
            word,
            "option"
                | "options"
                | "flag"
                | "flags"
                | "switch"
                | "switches"
                | "modifier"
                | "modifiers"
                | "mode"
                | "modes"
                | "operation"
                | "operations"
                | "argument"
                | "arguments"
        )
    })
}

/// Whether the line at `heading_idx` is strong enough to end a hidden
/// ignorable region without a dedent. Heading wording alone is not
/// enough: its content must be more indented and independently satisfy
/// the flag-block recognizer. See S-071.
fn starts_attested_flag_section(lines: &[&str], heading_idx: usize) -> bool {
    let heading = lines[heading_idx];
    if !names_flag_section(heading.trim()) {
        return false;
    }
    let heading_indent = leading_whitespace(heading);
    let mut content_idx = heading_idx + 1;
    while content_idx < lines.len() && lines[content_idx].trim().is_empty() {
        content_idx += 1;
    }
    if content_idx >= lines.len() || leading_whitespace(lines[content_idx]) <= heading_indent {
        return false;
    }
    let Some(flags_start) = flags_block_start(lines, content_idx) else {
        return false;
    };
    // One flag-shaped sample row is still cheap inside a worked example;
    // at least two independently parsed rows plus the heading vocabulary
    // above is the minimum evidence to reopen a same-indent section. See
    // S-071.
    let (_, entries, _, _, _, _) = scan_flags_block(lines, flags_start, false);
    entries.len() >= MIN_ATTESTED_SECTION_FLAGS
}

/// True if `heading` mentions "command"/"commands"/"subcommand"/
/// "subcommands" as a whole word (case-insensitive) — spec §7 Tier B rule
/// 1's literal recognized-heading test. Matches `"Commands:"`,
/// `"Available Commands:"`, `"SUBCOMMANDS"`, and prose like `"These are
/// common Git commands used in various situations:"`.
fn mentions_commands_word(s: &str) -> bool {
    s.split(|c: char| !c.is_alphanumeric())
        .map(|w| w.to_lowercase())
        .any(|w| {
            matches!(
                w.as_str(),
                "command" | "commands" | "subcommand" | "subcommands"
            )
        })
}

/// True if `heading` mentions "operation"/"operations" as a whole word —
/// llvm-ar's `OPERATIONS:` table, an invocation verb the same class of
/// evidence as "command(s)". Deliberately narrower than
/// [`mentions_commands_word`]: feeds only [`is_recognized_command_heading`],
/// never [`command_mode_seed`]. See S-022.
fn mentions_operations_word(s: &str) -> bool {
    s.split(|c: char| !c.is_alphanumeric())
        .map(|w| w.to_lowercase())
        .any(|w| matches!(w.as_str(), "operation" | "operations"))
}

// Rule 3's name-shape test (`^[a-z][a-z0-9_.-]*$`) lives in
// `mandible_core::is_command_name_shaped` (imported above) — it's also half
// of the coverage harness's structure-sanity check (spec §13.1), so there
// is exactly one definition of "looks like a name, not a fabricated
// fragment" rather than two that could drift apart.

/// Parse raw `--help` text into structured pieces, with no framework
/// knowledge — the generic layout engine alone (spec §7 Tier B step 2).
/// Equivalent to `parse_with_profile(raw, None, None)`. `#[cfg(test)]`:
/// the one production caller always calls [`parse_with_profile`] directly
/// with a known name.
#[cfg(test)]
pub fn parse(raw: &str) -> ParsedHelp {
    parse_with_profile(raw, None, None)
}

/// [`parse`], but naming the tool whose `--help` this is — see
/// [`parse_with_profile`]'s `tool_name` parameter.
#[cfg(test)]
fn parse_named(raw: &str, tool_name: &str) -> ParsedHelp {
    parse_with_profile(raw, None, Some(tool_name))
}

/// Same engine as [`parse`], but consulting `profile`'s framework-specific
/// heading vocabulary when present (spec §7 Tier B step 1). `None`
/// reproduces [`parse`]'s generic behavior exactly, so both degradation
/// levels share one engine instead of forking into two.
///
/// `tool_name` is the probed tool's own root name when known. It feeds
/// the usage-block scanner's "starts a new entry" test alongside the
/// `usage:`/`or:` markers. `None` is always safe: it only makes the
/// name-based half of that test inert, never wrong.
pub fn parse_with_profile(
    raw: &str,
    profile: Option<&FrameworkProfile>,
    tool_name: Option<&str>,
) -> ParsedHelp {
    // Strip terminal escape sequences over the whole document, once,
    // before any layout analysis: headings, indentation and column gaps
    // are all measured on this raw string, so an escape sequence left in
    // place corrupts every one of those measurements. systemd-creds
    // glues a reset code onto its own heading (`[0mCommands:`), which
    // fuses into one alphanumeric run that matches no recognized heading
    // word. See S-002.
    let raw = strip_escapes(raw);
    let raw = overstrike::resolve_underline(&raw).into_owned();
    // Read before the rewrites below, so the text is the tool's own.
    let examples = examples::capture(&raw, tool_name);
    // A leading option-rejection diagnostic (`fuser`'s `Invalid option
    // --help`, `Xvfb`'s `Unrecognized option: --help`, `nfsidmap`'s
    // `invalid option -- '-'`) is the tool's own complaint about the probe,
    // not part of its document, and merging it into the root description or
    // a heading is the same S-029/S-091 hazard a banner line already is
    // (spec §7 Tier B rule 11's Why paragraph). Dropped once, here, before
    // any layout analysis sees it. See docs/shapes.md S-162.
    let raw = strip_leading_diagnostic_line(&raw);
    // lowdown's man-page-like rendering (nix/Lix, issue #138) writes
    // every entry, command or option alike, as a `·`-led bullet row and
    // sometimes wraps a group label across two physical lines. Rewritten
    // away here, once, for the same reason the escape strip above runs
    // first: every later measurement (heading text, indentation, column
    // gaps) must see the plain row, not the decorated one. See docs/shapes.md
    // S-143, S-144.
    let raw = rewrite_lowdown_bullets(&raw, tool_name);
    let raw = rule_heading::rewrite_rule_bracketed_headings(&raw);
    // A table of bracket-wrapped option rows (jarsigner) reads as plain rows.
    let raw = nested_bracket_rows::normalize(&raw).into_owned();
    let raw = bracket_rows::unwrap_bracketed_rows(&raw).unwrap_or(raw);
    // A heading that shares its physical line with the first row of its
    // own table is rewritten into the two lines it means before the
    // engine below ever sees it. Doing it here, once, keeps the recovered
    // row subject to every block-level decision alongside the rows
    // beneath it, rather than bolted on afterwards. See S-018.
    let mut parsed = match split_shared_heading_rows(&raw) {
        Some((rewritten, bnf_row_lines)) => {
            parse_body(&rewritten, profile, tool_name, &bnf_row_lines)
        }
        None => parse_body(&raw, profile, tool_name, &std::collections::HashSet::new()),
    };
    parsed.examples = examples;
    overstrike::resolve_labels(&mut parsed);
    parsed
}

/// The recovered usage block: where scanning stopped, the synopsis
/// entries, and the operands read out of them.
struct UsageScan {
    next_index: usize,
    entries: Vec<String>,
    positionals: Vec<Entity>,
    /// True when a bare `Usage:` label (nothing else on its own line) was
    /// followed by the tool's own name-only line opening its root
    /// invocation form (dmsetup's shape) — the positional evidence
    /// [`scan_headingless_usage_command_table`] requires, so that scan is
    /// only ever tried for documents that actually have this idiom, never
    /// for an ordinary `Usage: prog [opts]` tool whose body happens to
    /// start at the same indent as a table row (`ar`'s modifier tables).
    /// See docs/shapes.md S-169.
    recovered_bare_root_stanza: bool,
}

/// Walk the usage block starting at `start`, folding wrapped continuation
/// lines into one entry each. See docs/shapes.md S-001 and S-037.
/// The scan's seeded state, computed from `lines[start]` alone: the block's
/// own indent, its first entry (empty when the label is bare, S-150), the
/// parallel line-to-entry index, and any square-bracket depth the seed
/// line itself leaves open (S-142, issue #143). Split out of
/// [`scan_usage_section`] to keep that function under the size ceiling.
struct SeedState {
    base_indent: usize,
    usage_entries: Vec<String>,
    line_entry_index: Vec<usize>,
    bracket_group_depth: i32,
    seed_is_bare: bool,
}

fn seed_usage_scan(
    lines: &[&str],
    start: usize,
    tool_name: Option<&str>,
    usage_lines: &mut Vec<String>,
) -> SeedState {
    let base_indent = leading_whitespace(lines[start]);
    // Drop a `<program>: ` prefix in front of this line's own usage label
    // (S-162): the C fprintf idiom's diagnostic prefix, never the label
    // itself.
    let seed_trimmed = strip_name_prefixed_usage_label(lines[start], tool_name);
    // A usage label can sit glued directly to the tool's own name with no
    // space (`mksquashfs`'s `SYNTAX:mksquashfs source1 ...`). Drop the
    // label before seeding, the same way the render layer already drops a
    // spaced `usage:`/`or:` label, so the stored entry opens with the
    // tool's own invocation instead of an unrecognized word. See S-142,
    // issue #143.
    let seed_glued_offset =
        tool_name.and_then(|name| label_glued_to_tool_name(&seed_trimmed, name));
    let seed_text = match seed_glued_offset {
        Some(offset) => seed_trimmed[offset..].to_string(),
        None => seed_trimmed.clone(),
    };
    usage_lines.push(seed_text.clone());
    // A usage label alone on its own line ("Usage:" with nothing after
    // it) contributes no form of its own — the real forms sit on the
    // lines below it. See S-150.
    let seed_is_bare = seed_glued_offset.is_none() && is_bare_usage_label(&seed_trimmed);
    let usage_entries = if seed_is_bare {
        Vec::new()
    } else {
        vec![seed_text.clone()]
    };
    // Parallel to `usage_lines`: which `usage_entries` index each
    // physical line was folded into — a wrapped entry (sg_sanitize's
    // five-line synopsis) spans several lines but is one entry, and
    // [`primary_synopsis_lines`] needs every one of them. `usize::MAX`
    // marks a physical line that opened no entry of its own — a bare
    // usage label, or (rarely) a stray continuation before any entry has
    // started — so it can never coincide with a real entry index.
    let line_entry_index = vec![if seed_is_bare { usize::MAX } else { 0usize }];
    // Depth of a square-bracket group still open at the end of the seed
    // line — `mksquashfs`'s own `[-e list of` never closes before its
    // line ends, and the continuation `exclude dirs/files]` resumes it at
    // column zero, a shape the content-shape fallback below cannot see
    // from the continuation's own first character alone. See S-142,
    // issue #143.
    let bracket_group_depth = bracket_depth_delta(&seed_text).max(0);
    SeedState {
        base_indent,
        usage_entries,
        line_entry_index,
        bracket_group_depth,
        seed_is_bare,
    }
}

/// Records one physical line already decided to belong to the usage
/// block: starts a fresh entry, joins the open one, or — reachable only
/// right after a bare usage label whose very next line fails the
/// own-name/marker test (bpftrace's own wrapper scripts, `killsnoop.bt`
/// and siblings, share one generic `USAGE:` block that never repeats the
/// wrapper's own name) — opens the first entry from this line rather than
/// dropping it, since the bare label already contributed no text of its
/// own (S-150) and losing this line outright would violate AGENTS.md
/// §3.9. Split out of [`scan_usage_section`] to keep that function under
/// the size ceiling.
fn record_usage_line(
    l: &str,
    starts_new_entry: bool,
    usage_lines: &mut Vec<String>,
    usage_entries: &mut Vec<String>,
    line_entry_index: &mut Vec<usize>,
) {
    let trimmed = l.trim().to_string();
    usage_lines.push(trimmed.clone());
    if starts_new_entry {
        // A form keeps the indentation its author gave it (spec §4.1): ip
        // lines its second form up under the first. Only the display form
        // carries it; `usage_lines` stays trimmed since it reads tokens,
        // never columns.
        usage_entries.push(l.trim_end().to_string());
    } else if let Some(last) = usage_entries.last_mut() {
        // The backslash is the join, the same way a single space is
        // elsewhere: without dropping it, the displayed synopsis reads
        // `--type <type> \ --id <id>`, a continuation marker stranded
        // mid-line.
        if last.ends_with('\\') {
            last.pop();
            let trimmed_tail = last.trim_end().len();
            last.truncate(trimmed_tail);
        }
        last.push(' ');
        last.push_str(&trimmed);
    } else {
        // The first form after a bare label keeps its author's indentation
        // like every later form, so the forms stay aligned. S-150.
        usage_entries.push(l.trim_end().to_string());
    }
    line_entry_index.push(usage_entries.len() - 1);
}

/// True when `usage_lines` names nothing yet but the bare `Usage:` marker
/// itself — the precondition for [`stanza_continuation_head`]'s own
/// `bare_usage_label_only` gate. See docs/shapes.md S-169.
fn usage_label_names_nothing_yet(
    labelled_usage_start: Option<usize>,
    usage_lines: &[String],
) -> bool {
    labelled_usage_start.is_some()
        && usage_lines.len() == 1
        && usage_lines[0]
            .trim_end_matches(':')
            .eq_ignore_ascii_case("usage")
}

/// `lines[j]` continues the open usage stanza: either the ordinary
/// multi-stanza shape ([`looks_like_stanza_continuation_head`]), or — only
/// when `bare_usage_label_only` — the dmsetup idiom
/// ([`looks_like_bare_name_then_usage_fragment`]). See docs/shapes.md
/// S-169.
fn stanza_continuation_head(
    lines: &[&str],
    j: usize,
    name: &str,
    bare_usage_label_only: bool,
) -> bool {
    j < lines.len()
        && (looks_like_stanza_continuation_head(lines, j, name)
            || (bare_usage_label_only && looks_like_bare_name_then_usage_fragment(lines, j, name)))
}

/// A blank line inside a usage block ends it, except for the one
/// multi-stanza shape below. Returns the index to resume at, plus whether
/// the resumed stanza was pulled in under a bare `Usage:` label. `None`
/// means the block really has ended. Split out of [`scan_usage_section`]
/// to keep that function under the size ceiling.
fn continue_usage_block_across_blank(
    lines: &[&str],
    i: usize,
    labelled_usage_start: Option<usize>,
    tool_name: Option<&str>,
    usage_lines: &mut Vec<String>,
    usage_entries: &mut Vec<String>,
    line_entry_index: &mut Vec<usize>,
) -> Option<(usize, bool)> {
    let bare_usage_label_only = usage_label_names_nothing_yet(labelled_usage_start, usage_lines);
    if labelled_usage_start.is_none() || bare_usage_label_only {
        if let Some(name) = tool_name {
            let mut j = i + 1;
            // Deliberately not `looks_like_unlabeled_synopsis_line`
            // here: that test alone would also admit corepack's
            // headingless invocation-table rows (`corepack
            // enable [--install-directory #0] ...`), demoting a
            // real subcommand into fabricated usage text. See
            // S-016.
            let is_head = |lines: &[&str], j: usize| {
                stanza_continuation_head(lines, j, name, bare_usage_label_only)
            };
            if !is_head(lines, j) {
                if let Some(next) = lines.get(j) {
                    let t = next.trim_start();
                    if !t.is_empty() && is_prose_sentence(t) {
                        j += 1;
                    }
                }
            }
            if is_head(lines, j) {
                let trimmed = lines[j].trim().to_string();
                usage_lines.push(trimmed.clone());
                usage_entries.push(trimmed);
                line_entry_index.push(usage_entries.len() - 1);
                return Some((j + 1, bare_usage_label_only));
            }
        }
    }
    (labelled_usage_start.is_some()
        && foreign_form::blank_between_forms_of_one_command(lines, i, usage_entries.first()))
    .then_some((i + 1, false))
}

/// Where the block resumes past a bare usage label's own blank gap, and
/// whether a stanza was pulled in there. The stanza recognizer gets first
/// refusal: under a bare `Usage:` the line past the gap may be the tool's
/// own root invocation form, which is a stanza to record rather than a gap
/// to step over (`dmsetup`, `dmstats`, S-169). Otherwise the gap is only
/// skipped, since a bare label contributed no content to lose
/// (`perlthanks`'s `Advanced usage:`, S-151).
fn resume_after_bare_label(
    lines: &[&str],
    mut i: usize,
    labelled_usage_start: Option<usize>,
    tool_name: Option<&str>,
    usage_lines: &mut Vec<String>,
    usage_entries: &mut Vec<String>,
    line_entry_index: &mut Vec<usize>,
) -> (usize, bool) {
    // Only a real gap is the recognizer's business: `fdisk` writes its
    // forms directly under its bare label, and reading past the first one
    // would drop it.
    if lines.get(i).is_some_and(|l| l.trim().is_empty()) {
        if let Some((next, recovered)) = continue_usage_block_across_blank(
            lines,
            i,
            labelled_usage_start,
            tool_name,
            usage_lines,
            usage_entries,
            line_entry_index,
        ) {
            return (next, recovered);
        }
    }
    while i < lines.len() && lines[i].trim().is_empty() {
        i += 1;
    }
    (i, false)
}

/// True when the line after the blank at `i` is a bracket flag row.
fn blank_resumes_bracket_row(lines: &[&str], i: usize) -> bool {
    lines.get(i + 1).is_some_and(|next| {
        let t = next.trim_start();
        !t.is_empty() && looks_like_bracket_flag_row(t)
    })
}

/// Column where the first argument after the tool's own name starts on
/// `line`, spaces only. A flag-led line indented to exactly this column
/// continues the synopsis (S-074, `corpus/pptpsetup/audit-seed2`).
fn hanging_column(line: &str, name: &str) -> Option<usize> {
    let at = line.find(name)?;
    if line[..at].contains('\t') {
        return None;
    }
    let after = &line[at + name.len()..];
    let gap = after.len() - after.trim_start_matches(' ').len();
    (gap > 0 && after.len() > gap).then_some(at + name.len() + gap)
}

fn scan_usage_section(
    lines: &[&str],
    start: usize,
    labelled_usage_start: Option<usize>,
    tool_name: Option<&str>,
    usage_lines: &mut Vec<String>,
) -> UsageScan {
    let mut i = start;
    let SeedState {
        base_indent,
        mut usage_entries,
        mut line_entry_index,
        mut bracket_group_depth,
        seed_is_bare,
    } = seed_usage_scan(lines, start, tool_name, usage_lines);
    // Running depth of an open parenthesized alternation group (LVM's
    // "any one is required" convention), tracked only for an
    // unlabelled synopsis: a member row routinely opens with `-`
    // itself, which the "a continuation line that reads as a flag
    // entry ends the block" check just below would otherwise
    // misread as ending the block. See S-088.
    let mut paren_group_depth: i32 = 0;
    // True for exactly the one loop iteration right after
    // `paren_group_depth` returns to zero — tells "a blank line right
    // after the group's own closing `)`" (still the same stanza's
    // trailing bracket-row flags) apart from an ordinary between-
    // stanza blank line. Reset unconditionally elsewhere.
    let mut just_closed_paren_group = false;
    // True for exactly the one loop iteration right after a bare `or`
    // form-separator line was consumed — forces the next physical line to
    // start a fresh usage entry even when it carries no marker or own-name
    // evidence of its own. See `is_bare_or_form_separator`.
    let mut force_new_entry_after_separator = false;
    // See [`UsageScan::recovered_bare_root_stanza`].
    let mut recovered_bare_root_stanza = false;
    // Column the open entry's first argument starts at (S-074).
    let mut hang_col = tool_name.and_then(|n| hanging_column(lines[start], n));
    i += 1;
    if seed_is_bare {
        let (next, recovered) = resume_after_bare_label(
            lines,
            i,
            labelled_usage_start,
            tool_name,
            usage_lines,
            &mut usage_entries,
            &mut line_entry_index,
        );
        recovered_bare_root_stanza = recovered;
        i = next;
    }
    while i < lines.len() {
        let l = lines[i];
        if l.trim().is_empty() {
            if paren_group_depth > 0 {
                // A blank line inside an unclosed group is not a shape
                // any real specimen produces; refuse to guess at what it
                // means rather than fabricate a continuation across it.
                paren_group_depth = 0;
                just_closed_paren_group = false;
            }
            if std::mem::take(&mut just_closed_paren_group) && blank_resumes_bracket_row(lines, i) {
                // The group's trailing bracket-row flags continue after
                // exactly one blank line (vgchange, S-088).
                i += 1;
                continue;
            }
            // Some tools write their unlabelled synopsis as one stanza
            // per operation mode: a description line, an own-name
            // head, continuation rows, with a blank line between
            // stanzas. LVM's own emitter is the specimen; adduser and
            // pydoc3 hit the identical shape with unrelated
            // formatters, so the predicates below key on structure,
            // never a tool's name. A blank line ended the usage block
            // unconditionally before this fix, so only vgck's first
            // stanza was ever read (`vgck --updatemetadata`, a flag,
            // was absent; lvconvert hides 26 more stanzas this way).
            //
            // Deliberately not "any blank line continues the block"
            // ([M-10]): it fires only for the unlabelled-synopsis
            // entry point, and only when the next non-consumed line is
            // itself unambiguous synopsis-head evidence. At most one
            // line in between may be skipped, and only when it reads
            // as a full sentence — the stanza's own description,
            // consumed here so it lands in neither the synopsis nor
            // the tool's description. See S-005.
            // dmsetup's own shape: a bare `Usage:` label with nothing else
            // on its line, a blank line, then the tool's own name heading
            // its root invocation form — the identical stanza-continuation
            // shape the unlabelled path already recognizes, just labelled.
            // Scoped to the label having named nothing yet: once a real
            // stanza is pulled in this way, further blank lines fall back
            // to the ordinary labelled rule below. See docs/shapes.md
            // S-169.
            if let Some((next, recovered)) = continue_usage_block_across_blank(
                lines,
                i,
                labelled_usage_start,
                tool_name,
                usage_lines,
                &mut usage_entries,
                &mut line_entry_index,
            ) {
                if recovered {
                    recovered_bare_root_stanza = true;
                }
                i = next;
                continue;
            }
            break;
        }
        let trimmed_start = l.trim_start();
        if labelled_usage_start.is_none() && paren_group_depth > 0 {
            // Already inside an open parenthesized alternation group:
            // every line up to the matching close is a member,
            // regardless of shape. A member row routinely opens with
            // `-` itself, which the flag-entry-ends-the-block check
            // below would otherwise misread — depth, not content, is
            // what says this line still belongs. See S-088.
            paren_group_depth += paren_depth_delta(trimmed_start);
            if paren_group_depth <= 0 {
                paren_group_depth = 0;
                just_closed_paren_group = true;
            } else {
                just_closed_paren_group = false;
            }
            let trimmed = l.trim().to_string();
            usage_lines.push(trimmed.clone());
            if let Some(last) = usage_entries.last_mut() {
                last.push(' ');
                last.push_str(&trimmed);
            }
            line_entry_index.push(usage_entries.len() - 1);
            i += 1;
            continue;
        }
        if labelled_usage_start.is_none()
            && paren_group_depth == 0
            && looks_like_paren_alternation_open(trimmed_start)
        {
            // Opens the group: hand off to the depth-tracking branch
            // above for every later line, but this opening row itself
            // still falls through to the ordinary flow just below,
            // which already appends it correctly (it is more indented
            // than the stanza head and, starting with `(` rather than
            // `-`, trips none of the content checks that would end the
            // block).
            paren_group_depth = paren_depth_delta(trimmed_start);
        }
        just_closed_paren_group = false;
        if is_bare_or_form_separator(trimmed_start) {
            // spec: a usage line whose only content is the word `or` (any
            // case, optional trailing colon) is a pure separator between
            // two usage forms, contributing no text to either one —
            // distinct from `or:` followed by real content on the same
            // line, which `starts_with_or_marker` already handles.
            // `sg_luns` writes its second synopsis form after a line
            // holding only `or`; without this, the word read as an
            // ordinary continuation and glued onto the end of the first
            // form's last token. See docs/shapes.md and
            // corpus/sg_luns/1.45.
            force_new_entry_after_separator = true;
            i += 1;
            continue;
        }
        let is_marker = usage_or_form::is_form_marker(lines, i, tool_name);
        let is_own_name =
            tool_name.is_some_and(|name| {
                starts_with_tool_name(trimmed_start, name)
                    || starts_with_tool_name_spelled_differently(trimmed_start, name)
            }) || repeats_first_form_program_word(trimmed_start, usage_entries.first(), tool_name);
        let starts_new_entry = is_marker || is_own_name || force_new_entry_after_separator;
        force_new_entry_after_separator = false;
        if starts_new_entry {
            hang_col = tool_name.and_then(|n| hanging_column(l, n));
        }

        // A line the one above it ended with a backslash is a
        // continuation by the tool's own explicit statement, and no
        // content test may overrule that. update-xmlcatalog's
        // backslash-wrapped synopsis tail begins with `--id`, which
        // the flag-start guard below would otherwise end the block
        // on, dropping `--del`/`--root`/`--type`. See S-011.
        let continues_previous_line = i > 0 && lines[i - 1].trim_end().ends_with('\\');
        if !starts_new_entry && !continues_previous_line {
            // A continuation line that itself reads as a flag entry
            // ends the usage block, even indented with no blank
            // separator: a usage continuation is an alternative
            // invocation form and never begins with a dash. curl's 13
            // flag rows sit one space under `Usage:` with no `Options:`
            // heading, and all 13 used to land in `usage` with zero
            // flags parsed. See S-074.
            if looks_like_flag_start(trimmed_start) && hang_col != Some(leading_whitespace(l)) {
                break;
            }
            // A section heading ends the usage block no matter how
            // far it is indented. Binutils ar indents its whole body,
            // including its heading, under the synopsis; indentation
            // alone would join the heading and all eight command rows
            // into one usage string and yield zero subcommands. See
            // S-075.
            if is_section_heading_line(trimmed_start) {
                break;
            }
            // A decorative dash-bracketed divider (tree's own
            // `------- Listing options -------`) is never a usage
            // continuation either. See S-064.
            if looks_like_dash_bracketed_heading(trimmed_start) {
                break;
            }
            // A line more indented than the base is not always a
            // continuation — only when it still reads as usage
            // grammar. sg_emc_trespass follows its usage line with two
            // ordinary sentences indented under it; the old rule
            // joined them onto the synopsis, and `extract_positionals`
            // mined their bare uppercase words as fabricated operands.
            // Drops the one prose line rather than ending the block:
            // mdadm interleaves a description under each of several
            // alternative `mdadm --mode ...` forms, so breaking on the
            // first would drop every later one. Guarded to lines
            // strictly more indented than the base — du's own
            // trailing sentence sits at the base indent and must keep
            // taking the base-indent fallback below. See S-003.
            // `looks_like_unpunctuated_description_continuation` widens
            // this the same way for a continuation with no terminal
            // period at all — makeconv's tab-indented description of what
            // the tool does, which otherwise folds straight into the
            // usage text. See docs/shapes.md S-135.
            if leading_whitespace(l) > base_indent
                && (is_prose_sentence(trimmed_start)
                    || looks_like_unpunctuated_description_continuation(l)
                    || form_desc_skip(labelled_usage_start, lines, (start, i), base_indent))
            {
                i += 1;
                continue;
            }
            // Below the base indent (never above it: `leading_whitespace`
            // is unsigned, so this also covers "equal to"), indentation
            // alone can't distinguish a genuine continuation (lsof) from
            // the block having ended (du) — fall back to content shape,
            // unless a square-bracket group opened on an earlier line is
            // still carried into this one at column zero. See S-142,
            // issue #143.
            if leading_whitespace(l) <= base_indent
                && bracket_group_depth <= 0
                && !usage_tab_table::continues_block(lines, i)
            {
                break;
            }
        }
        bracket_group_depth = if starts_new_entry {
            bracket_depth_delta(trimmed_start).max(0)
        } else {
            (bracket_group_depth + bracket_depth_delta(trimmed_start)).max(0)
        };
        record_usage_line(
            l,
            starts_new_entry,
            usage_lines,
            &mut usage_entries,
            &mut line_entry_index,
        );
        i += 1;
    }
    let positionals = finish_positional_recovery(
        usage_lines,
        labelled_usage_start,
        &usage_entries,
        &line_entry_index,
    );
    UsageScan {
        next_index: i,
        positionals,
        entries: usage_entries,
        recovered_bare_root_stanza,
    }
}

/// The tail of [`scan_usage_section`], split out to keep that function
/// under its own line ceiling (AGENTS.md §2). Scoped to a labelled block
/// for most unlabelled-synopsis shapes, with one exception: a
/// single-physical-line unlabelled synopsis (`memhog`) names its primary
/// form unambiguously, and the existence oracle already attests such a
/// line (S-001's own recognizer), so an operand recovered from it is not
/// reported as invented. See docs/shapes.md S-177.
fn finish_positional_recovery(
    usage_lines: &[String],
    labelled_usage_start: Option<usize>,
    usage_entries: &[String],
    line_entry_index: &[usize],
) -> Vec<Entity> {
    let unlabelled_single_line = labelled_usage_start.is_none() && usage_lines.len() == 1;
    let primary_lines = if labelled_usage_start.is_some() {
        primary_synopsis_lines(usage_entries, line_entry_index, usage_lines.len())
    } else if unlabelled_single_line {
        std::collections::HashSet::from([0])
    } else {
        std::collections::HashSet::new()
    };
    let cleaned = usage_tab_table::positional_lines(usage_lines);
    let lines = cleaned.as_deref().unwrap_or(usage_lines);
    extract_positionals_inner(lines, primary_lines, unlabelled_single_line, false)
}

/// The leading prose before the usage block, as the node description.
/// Paragraph-aware so a version or author banner can be dropped.
/// See docs/shapes.md S-001.
fn extract_description(
    lines: &[&str],
    description_bound: usize,
    usage_start: Option<usize>,
    i: usize,
    (table, lead): (Option<(usize, usize)>, Option<usize>),
) -> Option<String> {
    // A column-0 line inside the recovered usage block's own line range is
    // never description prose, whichever of the three entry shapes found
    // it — checking the range rather than re-testing
    // `starts_with_usage_prefix` is what keeps this correct for the
    // name-prefixed and unlabelled shapes too, neither of which starts
    // with `usage:` at its own line start. See S-001.
    let in_usage_block = |idx: usize| usage_start.is_some_and(|s| (s..i).contains(&idx));
    // Collected as paragraphs (blank-line-separated runs), not one flat
    // list, so a leading version/author/URL banner can be told apart from
    // the real description — see `is_banner_paragraph` below. A skipped
    // indented line (a usage continuation in this same zone, du's own
    // `  or: ...`) does not break the paragraph it sits inside.
    let is_prose_candidate = |j: usize| {
        let l = lines[j];
        let t = l.trim_start();
        leading_whitespace(l) == 0
            && !starts_with_usage_prefix(t)
            && !in_usage_block(j)
            && !looks_like_bnf_production_line(t)
            && !root_prose::is_bare_heading_word(lines, j)
            && !one_space_row::is_colon_flag_row(t)
            && !root_prose::is_flag_table_line(lines, table, j)
            && lead != Some(j)
    };
    // `Options:` and its kin at either edge of the description label the
    // block they sit beside; they are not the description. S-249.
    let edge_labels = root_prose::edge_label_lines(lines, description_bound, is_prose_candidate);
    let mut paragraphs: Vec<Vec<&str>> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut j = 0;
    while j < lines.len() && j < description_bound {
        let l = lines[j];
        if l.trim().is_empty() {
            if !current.is_empty() {
                paragraphs.push(std::mem::take(&mut current));
            }
        } else if is_prose_candidate(j) && !edge_labels.contains(&j) {
            current.push(l);
        }
        j += 1;
    }
    if !current.is_empty() {
        paragraphs.push(current);
    }
    // clap's own template (and every framework that copies it) renders
    // name/version/author/homepage as one paragraph before the real
    // description — zoxide's own banner is the specimen. Only drop the
    // first paragraph, and only when it looks like this banner shape and
    // a later paragraph exists to fall back to. See S-068.
    // The tool's own option-error complaint (ssh-keygen's `unknown option
    // -- -`) is checked first and independently: unlike a banner, it is
    // allowed to drop the only leading paragraph. See S-039.
    let drop_first_paragraph = match paragraphs.first() {
        Some(first) if is_option_error_paragraph(first) => true,
        Some(first) if paragraphs.len() > 1 && is_banner_paragraph(first) => true,
        _ => false,
    };
    // Handed over with its line structure intact — one `\n` per source
    // line, `\n\n` between paragraphs — rather than pre-flattened with
    // spaces: deciding which break is hard-wrap and which is real
    // structure is `Text::sanitize`'s job (spec §4.1), and joining early
    // throws that evidence away first. grep's `Example: grep -i 'hello
    // world' menu.h main.c` needs its own line kept. See S-069.
    let kept: Vec<Vec<&str>> = if drop_first_paragraph {
        paragraphs.into_iter().skip(1).collect()
    } else {
        paragraphs
    };
    let description = kept
        .iter()
        .map(|paragraph| paragraph.join("\n"))
        .filter(|paragraph| !paragraph.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    if description.is_empty() {
        None
    } else {
        Some(description)
    }
}

/// Real prose that sits after every flags/choices row a headingless
/// document carries (`ar`'s own "supported targets: ..."/"Report bugs
/// to..." trailer, `ntfsfallocate`'s "Developers' email address:
/// .../News, support..."), recovered from the tail of the document
/// backward: a run of non-empty, column-0, non-flag-shaped lines ending
/// at the last line. Stops at the first blank line, indented line, or
/// flag-shaped/heading line, so it never reaches back into the table
/// itself — only genuine trailer text past every row `flag_start` and
/// `scan_entries` already own. See docs/shapes.md S-165.
fn trailing_prose_after_flags_block(lines: &[&str], flag_start: usize) -> Option<String> {
    let mut tail: Vec<&str> = Vec::new();
    let mut k = lines.len();
    while k > flag_start {
        let idx = k - 1;
        let l = lines[idx];
        if l.trim().is_empty() || leading_whitespace(l) != 0 {
            break;
        }
        let t = l.trim_start();
        // A getopt-family "bad option" complaint (S-162), however it is
        // decorated (Xvfb's own `(EE) Unrecognized option: --help`), is
        // diagnostic noise about the probe's own `--help` argument, never
        // real description prose. Discards the whole tail collected so
        // far, not just this line: the diagnostic marks everything back
        // to it as the same noisy preamble, not genuine trailer text.
        // Substring, not `is_option_error_line`'s own line-opening test:
        // that test's prefix rule refuses a decorated line like this one.
        let lower = t.to_ascii_lowercase();
        let is_diagnostic = [
            "unknown option",
            "invalid option",
            "illegal option",
            "unrecognized option",
        ]
        .iter()
        .any(|kw| lower.contains(kw));
        if is_diagnostic {
            return None;
        }
        if looks_like_flag_start(t) || is_section_heading_line(t) {
            break;
        }
        tail.push(l);
        k -= 1;
    }
    tail.reverse();
    non_empty_text(&tail.join("\n")).map(|t| t.as_str().to_string())
}

/// Walk the document body after the description, emitting flags,
/// subcommands, modifiers, positionals and environment variables as
/// each recognized section shape is met. Returns the entry counts
/// `compute_confidence` scores. See docs/shapes.md S-013 and S-019.
/// The mutable state the body scan threads through every branch.
/// Bundled so a branch can be lifted into its own function without a
/// ten-argument signature.
/// The command-table tail: a recognized heading, a sticky chain, or the
/// bare-word fallback, whichever the block turns out to be.
/// See docs/shapes.md S-017 and S-053.
fn emit_command_table(inp: &BodyInput, h: &Heading, mut i: usize, st: &mut BodyScan) -> usize {
    let raw = inp.raw;
    let lines = inp.lines;
    let profile = inp.profile;
    let heading = &h.heading;
    let heading_indent = h.heading_indent;
    // A framework-declared non-command heading both refuses this
    // block and breaks the engine's sticky same-indent chain, so
    // nothing after it inherits a `st.command_mode` this heading
    // positively contradicts.
    let is_declared_non_command = profile.is_some_and(|p| {
        heading_matches_markers(&heading.to_lowercase(), p.non_command_heading_markers)
    });
    let recognized = is_recognized_command_heading(heading, profile);
    // Issue #3: ` - ` is accepted as an entry separator alongside the
    // usual column gap, but only when this block is already headed
    // for `emit_subcommands`. Scoping the decision to before the scan
    // is what keeps a bare ` - ` in ordinary prose from manufacturing
    // commands, the same failure class as apt-get's own description
    // paragraph, just via the column-gap rule instead.
    let allow_dash_separator = (recognized || st.command_mode) && !is_declared_non_command;

    // A headed command table whose rows use ` = ` as a separator, or
    // no separator at all — wpa_cli's `=`-separated rows,
    // fail2ban-client's wrapped continuations. See S-019.
    //
    // Gated on `recognized` alone, deliberately narrower than
    // `allow_dash_separator`, which also accepts a `st.command_mode`
    // chain: fail2ban-client's `Command:` block nests rows whose
    // descriptions wrap across further lines, and the engine's own
    // pseudo-heading rewind re-examines each such row once
    // `st.command_mode` is stuck on, satisfying every safeguard with
    // ordinary English words. `recognized` — true only when this
    // exact heading's own text names a command — is false for every
    // such pseudo-heading, so requiring it directly closes this off.
    if recognized && !is_declared_non_command {
        if let Some((end, entries)) = scan_bare_command_table(lines, i) {
            i = end;
            st.command_mode = true;
            st.in_ignorable_section = false;
            let raw_tokens = command_table_token_index(raw);
            let (seen, clean) = emit_headed_command_table(entries, &raw_tokens, st.result);
            st.total_entries += seen;
            st.clean_entries += clean;
            return i;
        }
    }

    // Busybox's applet list is a single flat, comma-separated run
    // under one heading, structurally distinct from every other
    // framework's per-line bare-word block, so it gets first refusal
    // here. Gated on the profile flag and this heading already being
    // recognized or continuing a `st.command_mode` chain. See S-093.
    if profile.is_some_and(|p| p.comma_separated_command_list)
        && (recognized || st.command_mode)
        && !is_declared_non_command
    {
        let (end, entries) = scan_comma_separated_commands(lines, i);
        i = end;
        st.command_mode = true;
        st.in_ignorable_section = false;
        st.command_group = heading_can_name_a_group(heading).then(|| heading.to_string());
        let (seen, clean) = emit_subcommands(heading, entries, st.result);
        st.total_entries += seen;
        st.clean_entries += clean;
        return i;
    }

    // A ragged-indent command table (docs/shapes.md S-103, S-104) gets
    // first refusal here too, not only from `scan_entries`'s own
    // leftover-row dispatch: pnpm's `Other:` heading opens directly on
    // an aliased row (`c, config`), so [`bare_block_end`]'s fixed-floor
    // block never truncates early the way it does for a *later* ragged
    // row, and the whole section — `c, config`, `init`, `publish`,
    // `stage` — reaches [`scan_bare_block`] as one block whose baseline
    // then folds every unaliased sibling into `c, config`'s own
    // description, which is then dropped whole for failing the name-
    // shape test (the comma). Gated the same way `allow_dash_separator`
    // is, so it never fires outside a heading already known to name
    // commands.
    if (recognized || st.command_mode) && !is_declared_non_command {
        let group = heading_can_name_a_group(heading).then(|| heading.to_string());
        if let Some((end, nodes)) = scan_ragged_command_run(lines, i, group.as_deref()) {
            i = end;
            st.command_mode = true;
            st.in_ignorable_section = false;
            st.command_group = group;
            st.total_entries += nodes.len();
            st.clean_entries += nodes.len();
            for node in nodes {
                st.result.try_push_subcommand(node);
            }
            return i;
        }
    }

    if is_avoptions_heading(heading) {
        if let Some(end) = scan_avoption_section(lines, i, heading, st.result) {
            return end;
        }
    }

    let block_start = i;
    let (end, entries) = scan_bare_block(lines, i, heading_indent, allow_dash_separator);
    i = end;
    if is_ignorable_heading(heading) {
        return i;
    }

    if is_declared_non_command {
        st.command_mode = false;
        let (seen, clean) = emit_choices(heading, entries, st.result);
        st.total_entries += seen;
        st.clean_entries += clean;
        return i;
    }

    // A lone sub-label with no rows of its own (`mksquashfs`'s `gzip
    // (default)`): its own rows sit deeper than it, so no branch below
    // looks past it into them. Captured before `entries` moves, used
    // only once the swallow names nothing real. See S-146.
    let sole_label =
        (entries.len() == 1 && entries[0].1.trim().is_empty()).then(|| entries[0].0.to_string());

    if recognized || st.command_mode {
        st.command_mode = true;
        // Only `recognized` (this exact heading's own text says
        // "commands") is strong enough to clear the flag here — the
        // `st.command_mode` sticky-chain half of this condition is not:
        // it can still be true from an *inherited* chain rather than
        // this heading's own evidence, which is exactly the kind of
        // indirect signal `st.in_ignorable_section` must not trust (see
        // its own doc comment on why the generic bare-block fallback
        // is deliberately excluded from clearing it).
        if recognized {
            st.in_ignorable_section = false;
        }
        st.command_group = heading_can_name_a_group(heading).then(|| heading.to_string());
        let before = st.result.subcommands.len();
        let (seen, clean) = emit_subcommands(heading, entries, st.result);
        st.total_entries += seen;
        st.clean_entries += clean;
        if st.result.subcommands.len() == before {
            set_pending_bare_label(st, sole_label, lines, i);
        }
    } else if let Some(text) = syntax_legend::legend_paragraph(heading, &lines[block_start..i]) {
        st.command_mode = false;
        st.result.description = Some(match st.result.description.take() {
            Some(d) => format!("{d}\n\n{text}"),
            None => text,
        });
    } else {
        st.command_mode = false;
        // A word grid no flag owns is prose about the tool (S-206).
        if find_owning_flag_index(heading, &st.result.flags).is_none()
            && take_word_grid(heading, &lines[block_start..end], st.result)
        {
            return i;
        }
        if labelled_values::take_labelled_values(heading, &lines[block_start..end], st.result) {
            return i;
        }
        if find_owning_flag_index(heading, &st.result.flags).is_none()
            && positional_choices::take_operand_values(heading, &entries, st.result)
        {
            return i;
        }
        set_pending_bare_label(st, sole_label, lines, i);
        let ((seen, clean), next) = left_edge_footer::emit_choices_or_footer(
            heading,
            (heading_indent, h.heading_idx),
            lines,
            (block_start, end),
            entries,
            st.result,
        );
        st.total_entries += seen;
        st.clean_entries += clean;
        i = next;
    }
    i
}

/// Remember `label` as [`BodyScan::pending_bare_label`] when it is a
/// plausible group name, this document isn't mid-suppressed section, and
/// the row right after it starts a table that actually describes its
/// rows. Rejects a label ending in a space before its own colon
/// (`"OPTIONS :"`, `split_shared_heading_row`'s own BNF splitting,
/// S-042, never human-written). See S-146.
fn set_pending_bare_label(st: &mut BodyScan, label: Option<String>, lines: &[&str], next: usize) {
    if let Some(label) = label {
        if !st.in_ignorable_section
            && heading_can_name_a_group(&label)
            && !label.trim_end().ends_with(" :")
            && !text_is_already_root_description(&label, st.result)
            && pending_label_names_a_real_table(lines, next)
        {
            st.pending_bare_label = Some(label);
        }
    }
}

/// True when `text` is, verbatim (trimmed), the node's own root
/// `description` — already decided by [`extract_description`] before
/// this body scan runs. A sentence already spent as the root description
/// is not available a second time as a group label (S-164): Xvfb's own
/// `use: X [:<display>] [option]` line is both, and a group repeating the
/// description word for word is never new information (AGENTS.md §3.9's
/// own reasoning, applied to a label instead of a dropped row). See
/// docs/shapes.md S-164.
fn text_is_already_root_description(text: &str, result: &ParsedHelp) -> bool {
    result
        .description
        .as_deref()
        .is_some_and(|d| d.trim() == text.trim())
}

/// True when the row at `lines[idx]` is flag-shaped and documents a real
/// description, on its own line (a column gap) or on a deeper-indented
/// line beneath it — tells a genuine option table (`mksquashfs`'s own
/// compressor rows) apart from a flat, undescribed value list (`tar`'s
/// own "*This* tar defaults to:" line and its neighbor). O(1) only: a
/// full block scan here, once per heading candidate, is the quadratic
/// trap AGENTS.md §3 warns against. See docs/shapes.md S-146.
fn pending_label_names_a_real_table(lines: &[&str], idx: usize) -> bool {
    let Some(line) = lines.get(idx) else {
        return false;
    };
    if !looks_like_flag_start(line.trim_start()) {
        return false;
    }
    if find_description_gap(line).is_some() {
        return true;
    }
    let indent = leading_whitespace(line);
    lines
        .get(idx + 1)
        .is_some_and(|next| !next.trim().is_empty() && leading_whitespace(next) > indent)
}

/// The read-only inputs every body-scan branch needs.
struct BodyInput<'a> {
    raw: &'a str,
    lines: &'a [&'a str],
    usage_lines: &'a [String],
    profile: Option<&'a FrameworkProfile>,
    bnf_row_lines: &'a std::collections::HashSet<usize>,
}

/// Recover the flag a stanza head line names, under the group its own
/// description sentence gave it. A head naming exactly one flag is
/// [`recover_stanza_head_flag`]'s shape; a head naming a leading flag's
/// own literal value plus further required flags (`lvcreate --type raid
/// -L|--size Size[m|UNIT] VG`) is not, so the fallback runs only when the
/// first recognizer stays silent, never both, since either would
/// otherwise recover the same leading flag twice. See docs/shapes.md
/// S-147.
fn recover_stanza_head_flags(
    heading: &str,
    tool_name: Option<&str>,
    stanza_label: Option<&str>,
    st: &mut BodyScan,
) {
    if let Some(mut flag) = recover_stanza_head_flag(heading, tool_name) {
        if let Some(label) = stanza_label {
            flag.group = Some(label.to_string());
        }
        if st.result.flags.len() < MAX_RECOVERED_ENTRIES {
            st.result.flags.push(flag);
        }
    } else if let Some(mut flag) = recover_stanza_head_leading_flag_value(heading, tool_name) {
        if let Some(label) = stanza_label {
            flag.group = Some(label.to_string());
        }
        if st.result.flags.len() < MAX_RECOVERED_ENTRIES {
            // Tracked separately from `result.flags` so the usage-block
            // dedup (`usage_flag_names_a_new_literal_value`) can tell "a
            // leading-value recovery of this exact shape already named a
            // different literal" apart from any other reason a spelling
            // might already be present, and relax only for the former.
            st.result.leading_value_recoveries.push(flag.clone());
            st.result.flags.push(flag);
        }
    }
}

/// A heading with content indented beneath it. Each recognized section
/// shape gets first refusal in turn, and the bare-word block is the
/// fallback. See docs/shapes.md S-013, S-019 and S-020.
fn emit_heading_block(
    inp: &BodyInput,
    tool_name: Option<&str>,
    h: &Heading,
    mut i: usize,
    st: &mut BodyScan,
) -> usize {
    let raw = inp.raw;
    let lines = inp.lines;
    let usage_lines = inp.usage_lines;
    let profile = inp.profile;
    let bnf_row_lines = inp.bnf_row_lines;
    let line = h.line;
    let heading = &h.heading;
    let heading_indent = h.heading_indent;
    let heading_idx = h.heading_idx;

    // A headed block of undescribed `<tool> <word> ...` rows. S-179.
    if let Some(end) = recover_invocation_block(lines, heading_idx, tool_name, raw, st) {
        return end;
    }

    // Reaching here means genuinely more-indented content follows this
    // heading — LVM's own stanza shape, a head line naming a
    // mode-selecting flag followed by that mode's rows. Recovering
    // the flag is independent of what the content turns out to be, so
    // this runs once per heading rather than folded into any later
    // branch.
    //
    // Gated on `!st.in_ignorable_section`: bpftrace's own `EXAMPLES:`
    // block writes each example in the identical shape to a real
    // stanza head, and without this guard it fabricated `-e`/`-l`
    // rows that displaced the real, described ones. See S-071.
    //
    // A stanza with its own description sentence above its head line
    // labels its group with that sentence instead ([`stanza_description_above`]).
    // The head line is not lost: it becomes a usage form
    // (`st.result.usage`, spec §4.5). Pushed here because this is the
    // one place that knows the head line is about to stop being the
    // group label; `extract_positionals` has already run, so nothing
    // is mined out of the added line. See S-012.
    //
    // Capped, not deduplicated: `i` only ever advances, so no
    // physical line becomes `heading` twice; two identical entries
    // mean the tool printed the stanza twice. A scan of `usage` per
    // heading would be the quadratic shape `MAX_RECOVERED_ENTRIES`
    // exists for (instmodsh's repeated banner, S-072).
    let stanza_label = if st.in_ignorable_section {
        None
    } else {
        stanza_description_above(lines, heading_idx, tool_name)
    };
    if stanza_label.is_some() && st.result.usage.len() < MAX_RECOVERED_ENTRIES {
        st.result.usage.push(heading.clone());
    }
    if !st.in_ignorable_section {
        recover_stanza_head_flags(heading, tool_name, stanza_label.as_deref(), st);
    }

    // A headed command table whose first row sits on the heading's
    // own physical line (apt-ftparchive's `Commands: packages
    // binarypath [overridefile [pathprefix]]`), with remaining rows
    // column-aligned beneath it. Without this it vanishes whole into
    // the `heading` string and never reaches any scanner as data. See
    // S-018.
    //
    // Gated on `is_recognized_command_heading(label, ...)` for this
    // heading directly, never a `st.command_mode` chain, since a sticky
    // chain can reach an unrelated wrapped-prose block.
    if let Some((label, inline_row)) = split_heading_inline_row(line.trim()) {
        if !is_ignorable_heading(heading)
            && is_recognized_command_heading(label, profile)
            && !profile.is_some_and(|p| {
                heading_matches_markers(&label.to_lowercase(), p.non_command_heading_markers)
            })
        {
            if let Some(first_name) = leading_command_name(inline_row) {
                if let Some((end, mut entries)) = scan_bare_command_table(lines, i) {
                    entries.insert(0, (first_name, None));
                    i = end;
                    st.command_mode = true;
                    st.in_ignorable_section = false;
                    let raw_tokens = command_table_token_index(raw);
                    let (seen, clean) = emit_headed_command_table(entries, &raw_tokens, st.result);
                    st.total_entries += seen;
                    st.clean_entries += clean;
                    return i;
                }
            }
        }
    }

    // A modifier table (ar's ` command specific modifiers:`/
    // ` generic modifiers:`, llvm-ar's `MODIFIERS:`) gets first
    // refusal here: a `[a]` row is not `looks_like_flag_start`, and
    // under a heading containing "command" it went to
    // `emit_subcommands`, where every row failed the name-shape test.
    // See S-020.
    //
    // Falls through rather than `continue`ing when the block still
    // has content past the run: ar's ` generic modifiers:` is seven
    // bracket rows, then `@<file>`, then four real flags that must
    // keep the group they already carry.
    if let Some((end, rows)) = scan_modifier_table(lines, i) {
        i = end;
        if !is_ignorable_heading(heading) {
            // Positively-recognized structure clears the examples flag
            // and contradicts a command-mode sticky chain (ar's own
            // heading contains "command").
            st.in_ignorable_section = false;
            st.command_mode = false;
            let (seen, clean) =
                emit_modifiers(meaningful_flag_group(heading.clone()), rows, st.result);
            st.total_entries += seen;
            st.clean_entries += clean;
        }
        if i >= lines.len() || leading_whitespace(lines[i]) <= heading_indent {
            return i;
        }
    }

    // The argfile sigil row (spec §4.5) sometimes sits directly where
    // a modifier table's rows just ended — ar's `@<file>` row after
    // its modifier table — and `flags_block_start` below never sees
    // it there. Captured here instead, mirroring the modifier
    // branch's "falls through" shape. See S-021.
    if !is_ignorable_heading(heading) && i < lines.len() {
        if let Some(value_name) = argfile_row_value_name(lines[i].trim_start()) {
            let entry = argfile_flag_entry(lines[i], value_name);
            emit_argfile_flag(meaningful_flag_group(heading.clone()), entry, st.result);
            st.total_entries += 1;
            st.clean_entries += 1;
            i += 1;
            if i >= lines.len() || leading_whitespace(lines[i]) <= heading_indent {
                return i;
            }
        }
    }

    // An environment section (bpftrace's `ENVIRONMENT:`, node's
    // `Environment variables:`, mksquashfs's `Environment:`) — spec
    // §4.5's "strict-sections-only" rule made structural: unlike the
    // modifier table above, gated on the heading itself first, never
    // row shape alone, since a bare identifier plus a column gap is
    // indistinguishable from mysqlslap's own flush-left settings
    // table otherwise. See S-023.
    //
    // Falls through rather than `continue`ing, mirroring the modifier
    // branch, so a block running on past its rows into ordinary flags
    // does not lose those flags' group.
    if is_environment_heading(heading) && !is_ignorable_heading(heading) {
        if let Some((end, rows)) = scan_env_var_table(lines, i) {
            i = end;
            st.in_ignorable_section = false;
            st.command_mode = false;
            let (seen, clean) =
                emit_env_vars(meaningful_flag_group(heading.clone()), rows, st.result);
            st.total_entries += seen;
            st.clean_entries += clean;
            if i >= lines.len() || leading_whitespace(lines[i]) <= heading_indent {
                return i;
            }
        }
    }

    // Peek the first content lines to decide flags vs. bare-word. Not
    // just the *first*: some tools document a positional at the top of
    // their options table, and keying the whole decision off row one
    // threw the rest of the block away. See `flags_block_start`.
    if let Some(flags_start) = flags_block_start(lines, i) {
        // `flags_start` — never `heading_idx` — is the evidence: see
        // `split_shared_heading_rows`'s doc comment for why the BNF
        // fact is keyed on the row rather than the heading beside it.
        let heading_is_bnf = bnf_row_lines.contains(&flags_start);
        let (end, entries, packed, argfile_entry, is_plus_sigil, is_alternation) =
            scan_flags_block(lines, flags_start, heading_is_bnf);
        i = end;
        if is_ignorable_heading(heading) {
            st.command_mode = false;
            return i;
        }
        // A real, non-ignorable flags block — structurally strong
        // evidence we are not (or no longer) inside an examples-shaped
        // section. See `st.in_ignorable_section`'s own doc comment.
        st.in_ignorable_section = false;
        // A stanza's own description sentence outranks its head line
        // as the group's label, and only there — every other block
        // still takes `meaningful_flag_group`'s answer unchanged. See
        // S-012.
        //
        // A label equal, verbatim, to the root description is refused
        // (S-164): `grub-macbless`'s own `Mac-style bless on HFS or
        // HFS+` is both its description and this block's own would-be
        // heading, and a group repeating the description word for word
        // names nothing new.
        let group = stanza_label
            .clone()
            .or_else(|| meaningful_flag_group(heading.clone()))
            .filter(|g| !text_is_already_root_description(g, st.result));
        let row_indent = leading_whitespace(lines[flags_start]);
        st.resume_group = group
            .clone()
            .filter(|_| i < lines.len() && leading_whitespace(lines[i]) > row_indent)
            .map(|g| (g, row_indent));
        let (seen, clean) = emit_flags_block(
            group,
            entries,
            packed,
            RowRouting {
                is_plus_sigil: &is_plus_sigil,
                is_alternation: &is_alternation,
                // `argparse_subparser_quirk` is set only for
                // `Framework::Argparse` (see profile.rs), so it doubles
                // here as "this tool is argparse" for S-155's
                // brace-alternation gate, with no new profile field.
                is_argparse: profile.is_some_and(|p| p.argparse_subparser_quirk),
            },
            argfile_entry,
            st.result,
        );
        st.total_entries += seen;
        st.clean_entries += clean;
        st.section.options_met(st.command_mode);
        st.command_mode = false;
        return i;
    }

    // Argparse's subparser blocks get first refusal here, gated on
    // the profile explicitly opting in. Deliberately not also gated
    // on the heading reading "positional arguments": it was, and that
    // made `add_subparsers(title=...)`'s ordinary heading style
    // collapse the entire command tree — smokecli's fixture rendered
    // one node. The structural evidence the scan demands (a `{...}`
    // pseudo-entry with deeper lines beneath it) is strictly stronger
    // than the heading text was; a plain positional's `{...}` metavar
    // has nothing beneath it and is still never promoted. See S-073.
    if profile.is_some_and(|p| p.argparse_subparser_quirk) {
        if let Some((end, entries)) = scan_argparse_subparsers(lines, i, heading_indent) {
            i = end;
            st.command_mode = false;
            st.in_ignorable_section = false;
            st.command_group = heading_can_name_a_group(heading).then(|| heading.to_string());
            let (seen, clean) = emit_subcommands(heading, entries, st.result);
            st.total_entries += seen;
            st.clean_entries += clean;
            return i;
        }
    }

    // A framework-declared positional-operand heading. Sits directly
    // below the subparser scan since for argparse the two read the
    // same heading, and the subparser scan's `{...}`-with-entries
    // evidence is stronger than heading text alone. Also breaks the
    // sticky `st.command_mode` chain. See S-078.
    if profile.is_some_and(|p| {
        heading_matches_markers(&heading.to_lowercase(), p.positional_heading_markers)
    }) {
        let (end, entries) = scan_bare_block(lines, i, heading_indent, false);
        i = end;
        st.command_mode = false;
        st.in_ignorable_section = false;
        let (block_seen, block_clean) = emit_declared_positionals(entries, usage_lines, st.result);
        st.total_entries += block_seen;
        st.clean_entries += block_clean;
        return i;
    }

    emit_command_table(inp, h, i, st)
}

/// One candidate heading line and where it sits.
struct Heading<'a> {
    line: &'a str,
    heading: String,
    heading_indent: usize,
    heading_idx: usize,
}

/// A heading whose next non-blank line is not indented past it. The
/// block is still emitted when the shape is unambiguous on its own,
/// otherwise scanning rewinds past the heading. See docs/shapes.md S-016.
fn emit_flush_heading(
    lines: &[&str],
    profile: Option<&FrameworkProfile>,
    h: &Heading,
    mut i: usize,
    st: &mut BodyScan,
) -> usize {
    let heading = &h.heading;
    let heading_indent = h.heading_indent;
    let heading_idx = h.heading_idx;
    // An environment section flush with its own heading — no
    // indent step between "Environment variables:" and its first
    // row. node's real `--help` writes exactly this shape (both
    // at column 0). Gated on the row sitting at exactly
    // `heading_indent`, the same bar the same-indent command
    // table below requires. See S-023.
    if i < lines.len()
        && leading_whitespace(lines[i]) == heading_indent
        && is_environment_heading(heading)
        && !is_ignorable_heading(heading)
    {
        if let Some((end, rows)) = scan_env_var_table(lines, i) {
            i = end;
            st.in_ignorable_section = false;
            st.command_mode = false;
            let (seen, clean) =
                emit_env_vars(meaningful_flag_group(heading.clone()), rows, st.result);
            st.total_entries += seen;
            st.clean_entries += clean;
            return i;
        }
    }
    // A header-declared three-column option table (`Argument
    // Env-variable Description`, the whole `qemu-*-static` fleet):
    // checked before the word-grid reading below, which would otherwise
    // read this same header row as a one-row grid and silently discard
    // it (docs/design.md §7 Tier B rule 16). See docs/shapes.md S-166.
    if i < lines.len() && leading_whitespace(lines[i]) == heading_indent {
        if let Some((env_col, desc_col)) = three_column_env_table_header(lines[i]) {
            let (end, rows) = scan_three_column_env_table(lines, i + 1, env_col, desc_col);
            i = end;
            st.in_ignorable_section = false;
            st.command_mode = false;
            let (seen, clean) = emit_three_column_env_table(
                meaningful_flag_group(heading.clone()),
                rows,
                st.result,
            );
            st.total_entries += seen;
            st.clean_entries += clean;
            return i;
        }
    }
    // Nothing more-indented follows. openssl and BSD-style
    // listings generally present a command list as a same-indent
    // word grid: a heading followed by lines of several bare
    // identifier-shaped tokens, no descriptions. Starting a grid
    // requires >=3 name-shaped tokens on the trigger line (not
    // the >=2 for continuation rows), so a genuine two-word
    // heading (openssl's "Standard commands") is never itself
    // swallowed as the first grid row — it rewinds and is
    // re-examined as its own heading. See S-065.
    if i < lines.len()
        && leading_whitespace(lines[i]) == heading_indent
        && looks_like_word_grid_start(lines[i])
    {
        let grid_start = i;
        while i < lines.len() {
            if lines[i].trim().is_empty() {
                break;
            }
            if leading_whitespace(lines[i]) != heading_indent
                || !looks_like_word_grid_line(lines[i])
            {
                break;
            }
            i += 1;
        }
        if !is_ignorable_heading(heading) {
            st.in_ignorable_section = false;
            let recognized = is_recognized_command_heading(heading, profile);
            if recognized {
                st.command_mode = true;
            }
            let (seen, clean) = process_word_grid(
                heading,
                &lines[grid_start..i],
                recognized || st.command_mode,
                st.result,
            );
            st.total_entries += seen;
            st.clean_entries += clean;
        }
        return i;
    }
    // A command table that sits at the same indent as its own
    // heading rather than beneath it. dnf's flush command list is
    // the specimen; the engine's "content indented more than its
    // heading" rule cannot see it at all.
    //
    // Guarded much harder than the indented case, since this is
    // the shape [M-10] came in through: apt-get's own prose
    // paragraph fabricated the subcommands "and", "information",
    // "about", "them". The heading must be a recognized command
    // heading (never merely a line ending in a colon), every row
    // must be column-aligned, and there must be at least two such
    // rows. Prose is single-spaced, so it fails the second
    // test on its first line. The heading must also not itself
    // look like one of the rows: at a shared indent there is no
    // structural difference otherwise, and mysqlslap's own
    // `init-command    (No default value)` row was taken as a
    // heading, fabricating 28 subcommands out of MySQL settings. A
    // real heading is a single field; a row is two columns. See
    // S-092.
    let heading_is_itself_a_row = find_description_gap(lines[heading_idx]).is_some();

    if i < lines.len()
        && leading_whitespace(lines[i]) == heading_indent
        && !heading_is_itself_a_row
        && !is_ignorable_heading(heading)
        && is_recognized_command_heading(heading, profile)
    {
        if let Some((end, entries)) = scan_same_indent_entry_table(lines, i, heading_indent) {
            i = end;
            st.command_mode = true;
            st.in_ignorable_section = false;
            st.command_group = heading_can_name_a_group(heading).then(|| heading.to_string());
            let (seen, clean) = emit_subcommands(heading, entries, st.result);
            st.total_entries += seen;
            st.clean_entries += clean;
            return i;
        }
    }

    // Not actually a heading — but if it reads like an
    // introduction to a command list (git's own leading blurb,
    // whose group headings say nothing about "commands"
    // themselves), remember that. See S-070.
    if command_mode_seed(heading, profile) {
        st.command_mode = true;
    } else if !st.in_ignorable_section
        && heading_can_name_a_group(heading)
        && find_description_gap(h.line).is_none()
        && !text_is_already_root_description(heading, st.result)
        && pending_label_names_a_real_table(lines, heading_idx + 1)
    {
        // A flush heading whose own rows sit at its own column rather
        // than indented under it (`mksquashfs`'s ten `Xxx options:`
        // headings): remembered so the row right after still gets a
        // group from the headingless flags-block shortcut. The gap
        // check guards the heading line itself: `nm`'s own `@FILE  Read
        // options from FILE` row is not flag-shaped, so it reaches here
        // looking like a heading, but it is a real row. See S-146. A
        // line already spent as the root description is refused here
        // instead (S-164): Xvfb's own `use: X [:<display>] [option]` is
        // both its description and this shape's own heading candidate.
        st.pending_bare_label = Some(heading.clone());
    }
    // Rewind to just past the original line and continue scanning
    // it as its own candidate.
    i = heading_idx + 1;
    i
}

struct BodyScan<'a> {
    result: &'a mut ParsedHelp,
    command_mode: bool,
    in_ignorable_section: bool,
    obscured_ignorable_indent: Option<(usize, bool)>,
    total_entries: usize,
    clean_entries: usize,
    /// The most recent real heading whose block became subcommands
    /// (`emit_subcommands`'s own `group` argument, mirrored here), so
    /// `scan_ragged_command_run`'s directly-emitted nodes carry the same
    /// group a sibling row reached through the ordinary block scanners
    /// would. Best-effort only: `None` when no such heading has been seen
    /// yet, and never consulted by anything but that one call site. See
    /// docs/shapes.md S-103, S-104.
    command_group: Option<String>,
    /// A heading, or a bare sub-label swallowed as a heading's own lone
    /// entry, that named no rows of its own (`mksquashfs`'s flush `Xxx
    /// options:` headings, its `gzip (default)` sub-label). Taken by the
    /// very next loop iteration whether or not it is used. See S-146.
    pending_bare_label: Option<String>,
    /// The heading group and row indent of a headed flags block that ended
    /// at a nested table under its last row; the rows resuming at that
    /// indent keep the group. See docs/shapes.md S-188.
    resume_group: Option<(String, usize)>,
    /// The command section being read. See docs/shapes.md S-291.
    section: command_sections::CommandSection,
}

impl BodyScan<'_> {
    /// True while `lines[i]` sits inside an obscured ignorable fence; the
    /// fence closes where it reopens. See docs/shapes.md S-071.
    fn line_is_fenced(&mut self, lines: &[&str], i: usize) -> bool {
        let Some((marker_indent, prior_ignorable)) = self.obscured_ignorable_indent else {
            return false;
        };
        if !obscured_fence_reopens(lines, i, marker_indent) {
            return true;
        }
        self.obscured_ignorable_indent = None;
        self.in_ignorable_section = prior_ignorable;
        false
    }

    /// The group a flag row resuming at its block's own indent keeps; lines
    /// nested deeper leave it pending. See docs/shapes.md S-188.
    fn take_resume_group(&mut self, line: &str) -> Option<String> {
        let indent_here = leading_whitespace(line);
        match self.resume_group.take()? {
            (group, indent)
                if indent == indent_here && looks_like_flag_start(line.trim_start()) =>
            {
                Some(group)
            }
            kept if indent_here > kept.1 => {
                self.resume_group = Some(kept);
                None
            }
            _ => None,
        }
    }
}

/// True when the line above `i` ends in a backslash: line `i` is its
/// continuation, never a row. See S-011 and
/// corpus/jpackage/21.0.12.1-samples.
fn follows_backslash_line(lines: &[&str], i: usize) -> bool {
    i > 0 && lines[i - 1].trim_end().ends_with('\\')
}

fn scan_entries(
    inp: &BodyInput,
    tool_name: Option<&str>,
    mut i: usize,
    result: &mut ParsedHelp,
) -> (usize, usize) {
    let raw = inp.raw;
    let lines = inp.lines;
    let profile = inp.profile;
    let bnf_row_lines = inp.bnf_row_lines;
    // A run of command-group headings is recognized either by its own
    // wording or by being contiguous with an earlier signal — git's own
    // group headings never say "command" themselves, but the leading
    // blurb introducing them does. Seeding from the leading description
    // only, not the whole document, keeps this from lighting up on tar's
    // `--occurrence` description, which mentions "subcommands" in prose
    // describing something else. Deliberately not also seeded from
    // `st.result.usage`: containerd and ctr both write a docopt-style
    // `USAGE: <tool> ... command ...` synopsis, and seeding from that
    // alone turned their unrelated `VERSION:` block into a fabricated
    // subcommand named their own version string. See S-070.
    let command_mode = result
        .description
        .as_deref()
        .is_some_and(|d| command_mode_seed(d, profile));
    // True from the moment an `is_ignorable_heading` heading is captured
    // until a structurally strong block is recognized under a later,
    // non-ignorable heading. Gates [`recover_stanza_head_flag`]: bpftrace's
    // `EXAMPLES:` invocation lines are, line for line, indistinguishable
    // from a genuine LVM stanza head, and used to fabricate `-e`/`-l` flag
    // rows that displaced the real, described ones. Not reset by the
    // generic bare-block fallback the example lines actually take —
    // resetting there would clear the flag on the first example line and
    // reopen the fabrication on the second. See S-071.
    let in_ignorable_section = false;
    // Some hand-written help indents `Examples:` beneath the prose
    // sentence immediately before it, which would otherwise be promoted
    // to a heading and hide the marker from `is_ignorable_heading`
    // entirely. While this is `Some((indent, _))`, the whole region is
    // fenced before any emission path can see its rows; a physical
    // dedent, or an independently attested flag section at the marker's
    // indent or deeper, closes it. Separate from `st.in_ignorable_section`
    // so a fence opened inside an already-suppressed section restores
    // that suppression rather than clearing it. See S-071.
    let obscured_ignorable_indent: Option<(usize, bool)> = None;

    // 3. Section blocks: scan the rest of the output for a heading line
    // followed by more-indented content — or, if the first content already
    // looks like a flag entry, a headingless flags block (sed has none).
    // "Heading" is relative, not "column 0": tar indents its own headings
    // by one space while entries sit at two, so a block is recognized
    // whenever a line is followed by content indented more than it.
    let mut st = BodyScan {
        result,
        command_mode,
        in_ignorable_section,
        obscured_ignorable_indent,
        total_entries: 0usize,
        clean_entries: 0usize,
        command_group: None,
        pending_bare_label: None,
        resume_group: None,
        section: Default::default(),
    };
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() || follows_backslash_line(lines, i) {
            i += 1;
            continue;
        }
        if st.line_is_fenced(lines, i) {
            i += 1;
            continue;
        }
        if let Some(end) = take_no_option_row(lines, i, st.result, st.in_ignorable_section)
            .or_else(|| later_usage_form::take(lines, i, tool_name, st.result))
        {
            i = end;
            continue;
        }
        // A label that named no rows of its own, set one line ago by
        // either a flush heading's own rewind or a bare single-entry
        // swallow (S-146). Taken (cleared) here whether or not this row
        // turns out to be the headingless flags block it was set for, so
        // a label can never survive to name some later, unrelated block.
        let pending_group = st.pending_bare_label.take();
        let pending_group = pending_group.or_else(|| st.take_resume_group(line));
        // Headingless flags block: sed has no Options: heading at all; the
        // current line already looks like a flag entry, so it is scanned
        // in place. See S-052.
        if starts_headingless_block(line.trim_start()) {
            // Not a new row at all: a hard-wrapped prose sentence landed on
            // a dash-led word at its paragraph's own indent (zgrep's
            // excluded-options list, resolvconf's unsupported-options
            // list). The whole paragraph is recovered into the
            // description instead of being mined as fabricated flags. See
            // docs/shapes.md S-027.
            if is_wrapped_prose_continuation(lines, i) {
                let (end, text) = wrapped_prose_paragraph(lines, i);
                let own = st.result.description.take();
                st.result.description = Some(builtin_usage::append_paragraph(own, lines, i, text));
                i = end;
                continue;
            }
            // The row may still be one `split_shared_heading_rows`
            // recovered from a `:=` production the engine never
            // revisited as a heading — dcb and vdpa's `OPTIONS` row.
            // See S-042, noted as `bnf_row_lines`.
            let heading_is_bnf = bnf_row_lines.contains(&i);
            let (end, entries, packed, argfile_entry, is_plus_sigil, is_alternation) =
                scan_flags_block(lines, i, heading_is_bnf);
            i = end;
            let (seen, clean) = emit_flags_block(
                pending_group,
                entries,
                packed,
                RowRouting {
                    is_plus_sigil: &is_plus_sigil,
                    is_alternation: &is_alternation,
                    is_argparse: profile.is_some_and(|p| p.argparse_subparser_quirk),
                },
                argfile_entry,
                st.result,
            );
            st.total_entries += seen;
            st.clean_entries += clean;
            st.section.options_met(st.command_mode);
            st.command_mode = false;
            continue;
        }

        // Headingless invocation table (spec §7 Tier B): btrfs's command
        // table sits directly under a blank line, never introduced by a
        // heading. Requires every row to start with the tool's own name
        // at a word boundary as the positive evidence a heading would
        // otherwise supply. See S-016.
        if let Some(tool_name) = tool_name {
            if starts_with_tool_name(line.trim_start(), tool_name) {
                if let Some((end, nodes, seen, clean)) =
                    scan_headingless_invocation_table(lines, i, tool_name, raw)
                {
                    i = end;
                    st.total_entries += seen;
                    st.clean_entries += clean;
                    for node in nodes {
                        st.result.try_push_subcommand(node);
                    }
                    st.command_mode = false;
                    continue;
                }
            }
        }

        // A run of ragged-indent command-table rows: a short-alias prefix
        // (`i, install`) ragged-indents some rows against their unaliased
        // siblings, which defeats every fixed-indent block scanner below
        // and, left to the heading fallback, invents a command from a
        // wrapped description. Recognized directly first. Gated on
        // `st.command_group` too, not just `st.command_mode`, so an
        // inherited chain with no real command heading behind it
        // (`mysqlslap`'s flush-left settings table, S-092) never fires.
        // See docs/shapes.md S-103, S-104; corpus/pnpm/11.22.0.
        if st.command_mode && st.command_group.is_some() && !st.in_ignorable_section {
            if let Some((end, nodes)) =
                scan_ragged_command_run(lines, i, st.command_group.as_deref())
            {
                i = end;
                st.total_entries += nodes.len();
                st.clean_entries += nodes.len();
                for node in nodes {
                    st.result.try_push_subcommand(node);
                }
                continue;
            }
        }

        // A prose line ending in a comma runs on into the next line: a
        // heading never does, so the paragraph is description. See
        // docs/shapes.md S-261.
        if let Some(end) = absorb_run_on_prose(lines, i, st.result) {
            i = end;
            continue;
        }
        let heading_indent = leading_whitespace(line);
        let heading = line.trim().to_string();
        let heading_idx = i;
        if is_prose_sentence(&heading) {
            let mut marker_idx = heading_idx + 1;
            while marker_idx < lines.len() && lines[marker_idx].trim().is_empty() {
                marker_idx += 1;
            }
            if marker_idx < lines.len()
                && leading_whitespace(lines[marker_idx]) > heading_indent
                && is_obscured_fence_marker(lines[marker_idx].trim())
            {
                st.obscured_ignorable_indent = Some((
                    leading_whitespace(lines[marker_idx]),
                    st.in_ignorable_section,
                ));
                st.in_ignorable_section = true;
                st.command_mode = false;
                i = marker_idx + 1;
                continue;
            }
        }
        if is_ignorable_heading(&heading) {
            st.in_ignorable_section = true;
        }
        // A hard-wrapped prose sentence, whose second physical line the
        // indentation-alone heading rule would otherwise hand to the
        // flags scanner. Fenced whole.
        if let Some(end) = command_list_rows::region_end(inp, tool_name, heading_idx, &mut st) {
            i = end;
            continue;
        }
        i += 1;
        while i < lines.len() && lines[i].trim().is_empty() {
            i += 1;
        }
        let h = Heading {
            line,
            heading,
            heading_indent,
            heading_idx,
        };
        if i >= lines.len() || leading_whitespace(lines[i]) <= heading_indent {
            i = emit_flush_heading(lines, profile, &h, i, &mut st);
            continue;
        }
        if !st.in_ignorable_section {
            root_prose::relocate_heading_sentence(lines, h.heading_idx, st.result);
        }
        st.command_mode |= st.section.resumes(&h, lines, i);
        let before = st.result.subcommands.len();
        i = emit_heading_block(inp, tool_name, &h, i, &mut st);
        if st.result.subcommands.len() > before {
            st.section.listed_commands(&h);
        }
    }
    (st.total_entries, st.clean_entries)
}

/// Adds a comma run-on paragraph at `lines[at]` to the description; the
/// index past it. S-261.
fn absorb_run_on_prose(lines: &[&str], at: usize, result: &mut ParsedHelp) -> Option<usize> {
    let (end, text) = comma_run_on_paragraph(lines, at)?;
    let own = result.description.take();
    result.description = Some(builtin_usage::append_paragraph(own, lines, at, text));
    Some(end)
}

/// [`parse_with_profile`]'s engine, over text whose shared heading rows
/// have already been split out. `bnf_row_lines` records which row lines
/// came from a `:=` BNF production rather than an ordinary column-gap
/// heading, keyed on the row rather than the heading beside it.
/// A synopsis above an `Example usage:` label wins over that label.
fn without_example_label(
    labelled: Option<usize>,
    example: Option<usize>,
    unlabelled: Option<usize>,
) -> Option<usize> {
    labelled.filter(|_| example.is_none() || unlabelled.is_none())
}

/// The labelled usage line, the unlabelled synopsis line, and the one
/// of them the usage block starts at.
fn locate_usage_start(
    lines: &[&str],
    tool_name: Option<&str>,
) -> (Option<usize>, Option<usize>, Option<usize>) {
    let labelled_usage_start = lines.iter().position(|l| {
        let t = l.trim_start();
        starts_with_usage_prefix(t)
            || tool_name.is_some_and(|name| starts_with_name_prefixed_usage(t, name))
            || starts_with_extended_usage_label(t)
            || tool_name.is_some_and(|name| label_glued_to_tool_name(t, name).is_some())
    });
    // An `Example usage:` label heads sample invocations; a synopsis
    // above it keeps the usage. See S-196 and corpus/jfr/17.0.20.
    let example_label_at = labelled_usage_start.filter(|&at| is_example_usage_label(lines[at]));
    let scan_end = example_label_at.unwrap_or(lines.len());
    let unlabelled_synopsis_start = if example_label_at.is_some() || labelled_usage_start.is_none()
    {
        tool_name.and_then(|name| {
            let body_start = lines
                .iter()
                .position(|l| {
                    let t = l.trim_start();
                    !t.is_empty() && (looks_like_flag_start(t) || is_section_heading_line(t))
                })
                .unwrap_or(lines.len());
            // A manual loop, not `.position()`: a head shaped like one
            // whole LVM invocation form — the tool's own name plus its
            // flags on the same line — and labeled by a genuine prose
            // sentence above it (`stanza_description_above`) must stop
            // the search outright the moment it is seen, deferring the
            // entire document to the per-heading stanza path. `.position()`
            // would instead skip such a line and let a LATER, unlabeled
            // line claim the primary entry, abandoning every earlier
            // stanza (including this one) to neither path. Vgchange's own
            // bare `vgchange` head (no flag of its own) never triggers
            // this, since `stanza_description_above` requires one. See
            // docs/shapes.md S-137.
            let mut found = None;
            for (idx, l) in lines[..body_start.min(scan_end)].iter().enumerate() {
                // Excluded only when the form's own continuation is a
                // bracket flag row: the per-heading path this defers to
                // (`scan_flags_block`) reads that shape but not a
                // parenthesized alternation group (`pvchange`'s own first
                // form), which only the synopsis-fold path below still
                // understands. Deferring that shape too would drop its
                // flags rather than relabel them. See docs/shapes.md
                // S-137.
                let continuation_is_bracket_row = lines
                    .get(idx + 1)
                    .is_some_and(|n| looks_like_bracket_flag_row(n.trim_start()));
                if continuation_is_bracket_row
                    && stanza_description_above(lines, idx, Some(name)).is_some()
                {
                    break;
                }
                if command_list_rows::is_command_list_row(lines, idx, name) {
                    continue;
                }
                // The first block of a table of described invocation
                // blocks (`jfr print ...`) is a command, not the usage.
                // S-239.
                if heads_command_block_table(lines, idx, name) {
                    continue;
                }
                let t = command_list_rows::without_prompt(l.trim_start());
                // LVM's own emitter also writes a bare invocation line
                // (`vgck` alone) with all docopt notation on the rows
                // that continue it, invisible to
                // `looks_like_unlabeled_synopsis_line` alone. A bare
                // own-name line is accepted too, but only when the next
                // physical line is unambiguous flag-row evidence. See
                // S-005.
                if looks_like_unlabeled_synopsis_line(t, name)
                    || looks_like_bare_synopsis_head(lines, idx, name)
                {
                    found = Some(idx);
                    break;
                }
            }
            found
        })
    } else {
        None
    };
    let labelled_usage_start = without_example_label(
        labelled_usage_start,
        example_label_at,
        unlabelled_synopsis_start,
    );
    let usage_start = labelled_usage_start.or(unlabelled_synopsis_start);
    (labelled_usage_start, unlabelled_synopsis_start, usage_start)
}

/// Adds each usage-derived flag the block scan did not already recover and
/// returns the ones it left out, for [`usage_word_flags::add_unlisted`].
fn admit_usage_flags(usage_lines: &[String], result: &mut ParsedHelp) -> Vec<Entity> {
    let mut dropped = Vec::new();
    let cut_forms = usage_tab_table::flag_lines(usage_lines);
    for flag in extract_usage_flags(cut_forms.as_deref().unwrap_or(usage_lines)) {
        if result.flags.len() >= MAX_RECOVERED_ENTRIES {
            break;
        }
        if !flag_spelling_already_present(&flag, &result.flags)
            || usage_flag_names_a_new_literal_value(&flag, &result.leading_value_recoveries)
        {
            result.flags.push(flag);
        } else {
            dropped.push(flag);
        }
        // else: this spelling already names a flag the block scan
        // recovered, so the usage-derived, always-undescribed
        // duplicate is not added. "Let the described version win"
        // taken literally: the existing entry is never touched.
        // `usage_flag_names_a_new_literal_value` is the one exception
        // (S-147): a real, distinct literal value still gets added
        // for `merge_entity_bucket` to union later, rather than
        // silently replaced by whichever entity happened to land
        // first.
    }
    dropped
}

fn parse_body(
    raw: &str,
    profile: Option<&FrameworkProfile>,
    tool_name: Option<&str>,
    bnf_row_lines: &std::collections::HashSet<usize>,
) -> ParsedHelp {
    let lines: Vec<&str> = raw.lines().collect();
    let mut result = ParsedHelp::default();

    // Some tools answer `--help` with their man page rather than a help
    // summary — git bisect renders GIT-BISECT(1) in full, and feeding
    // that to this grammar fabricates subcommands from DESCRIPTION prose.
    // Man pages are Tier D's job (not yet implemented), so the honest
    // outcome here is no structure at all, rendered verbatim by the
    // caller (spec §7 Tier B step 3). See S-066.
    if looks_like_man_page(&lines) {
        return result;
    }

    let mut i = 0;
    // Physical usage lines (one string per source line, pre-join), kept
    // alive past the block below so the deferred `extract_usage_flags`
    // call can read the same per-line shape `extract_positionals` does.
    let mut usage_lines: Vec<String> = Vec::new();
    // 1. Usage block: one or more logical entries — each a `usage:`/
    // `or:`/own-name line plus whatever continues it. `usage_lines` stays
    // one string per physical line (feeds the [M-15] synopsis flag
    // grammar); `usage_entries` is the joined display/verbatim form
    // (`result.usage`).
    //
    // A line starts a new entry, regardless of indentation, when it is
    // itself a `usage:`/`Usage:` line, starts with the `or:` marker, or
    // begins with the tool's own name at a word boundary. Anything else
    // is a continuation, unless it ends the block.
    //
    // Indentation alone cannot decide "continuation vs. block end": git's
    // wrap sits more indented than `usage:`, lsof's sits at the same
    // indent as its marker, and du's trailing prose sentence sits there
    // too, yet must still end the block. Only content shape tells these
    // apart: more indented is always a continuation; at or below base
    // indent, a line continues only if it reads as usage grammar (a
    // docopt delimiter `[`, `<`, `{`). See S-037. Joined fragments are
    // separated by a single space, not re-flowed (spec §7).
    //
    // Entry point, tried in this order: (1) an ordinary `usage:`/`Usage:`
    // line anywhere; (2) the C fprintf idiom, nfsidmap's `nfsidmap:
    // Usage: nfsidmap [-vh] ...` (S-001); (3) only when neither appears,
    // an unlabelled synopsis bounded to the lines before the document's
    // real body starts.
    let (labelled_usage_start, _, usage_start) = locate_usage_start(&lines, tool_name);
    // A bare `Usage:` heading (nothing else on that line) whose following
    // rows each repeat the tool's own name plus one command word with an
    // optional-abbreviation suffix (`lldb-server`'s `v[ersion]`) names
    // subcommands, not usage forms. Tried before the ordinary usage scan
    // so it never gets a chance to fold these rows into `result.usage`
    // instead. See docs/shapes.md S-167.
    let mut form_description: Vec<String> = Vec::new();
    let mut lead = None;
    let optional_word_table = labelled_usage_start.and_then(|start| {
        tool_name.and_then(|name| scan_usage_optional_word_table(&lines, start, name))
    });
    if let Some((end, nodes)) = optional_word_table {
        i = end;
        result.push_subcommands(nodes);
    } else if let Some(start) = usage_start {
        let scan = scan_usage_section(
            &lines,
            start,
            labelled_usage_start,
            tool_name,
            &mut usage_lines,
        );
        i = scan.next_index;
        result.positionals = scan.positionals;
        result.usage = scan.entries;
        lead = lead_synopsis::prepend(&mut result.usage, &lines, labelled_usage_start, tool_name);
        form_description = form_description_lines(&lines, labelled_usage_start, start, i);
        // An extended usage label (`Example usage:`) whose rows are all
        // `<tool> <word> ...` also names subcommands; the rows stay usage
        // forms too. S-179.
        if let Some((_, nodes)) = labelled_usage_start
            .zip(tool_name)
            .and_then(|(at, name)| scan_invocation_block(&lines, at, name, raw))
        {
            result.push_subcommands(nodes);
        }
        // A command table sitting directly under the root's own labelled
        // usage block, one line per command, rows never repeating the
        // tool's own name (`dmsetup`'s second block). Gated on
        // `recovered_bare_root_stanza`, not merely a labelled block, so an
        // ordinary `Usage: prog [opts]` tool whose body starts at the same
        // indent as a real table (`ar`'s modifier tables) is never
        // mistaken for this shape — the position right after the tool's
        // own *recovered root stanza* is the evidence, not "some usage
        // block existed somewhere". Every emitted node is
        // invocation_attested, never heading_attested: a usage block is
        // not a heading. See docs/shapes.md S-169.
        if scan.recovered_bare_root_stanza {
            if let Some((end, nodes)) =
                scan_headingless_usage_command_table(&lines, i, tool_name, raw)
            {
                i = end;
                result.push_subcommands(nodes);
            }
        }
        // A block right under the usage line naming each positional's own
        // description (`invoke-rc.d`'s `basename - Initscript ID...`).
        // Consumed only when every row matches a positional this usage
        // block just recovered, so it can never eat unrelated prose. See
        // docs/shapes.md S-127.
        i = apply_positional_description_block(&lines, i, &mut result.positionals);
        // `memhog`'s own `Policies: preferred-many local interleave
        // membind preferred default` enumerates what its own `policy`
        // positional accepts — S-168's colon-introduced choice list
        // shape, on the same line rather than an indented block beneath
        // it. Narrowly scoped to that literal label, never generalized
        // (S-168's own general case was declined as materially larger
        // and riskier): recovers the choices this line would otherwise
        // lose once it stops being swallowed whole into the root
        // description (AGENTS.md §3.9). See docs/shapes.md S-177.
        attach_policies_line_choices(&lines, &mut result.positionals);
    }

    // 2. Leading prose before the usage block (or before the first
    // section, if there's no usage block) becomes the description.
    //
    // `leading_prose_bound` is O(lines.len()) and must be computed once
    // here, not inside the loop condition below — re-running it per
    // iteration made this function quadratic, found via the coverage
    // harness (spec §13.1) parsing a degenerate input in minutes instead
    // of milliseconds.
    let prose_bound = leading_prose_bound(&lines);
    let mut description_bound = i.max(prose_bound);
    // A headingless table with no blank line ahead of it reaches
    // `leading_prose_bound`'s whole-document fallback untouched, so its
    // option rows land in the description too, doubling text
    // `scan_entries` below recovers anyway. Not gated on `usage_start`
    // being absent (Xvfb has none; `memhog`'s one usage line covers only
    // `i` lines, so the fallback still swallows what follows): the shared
    // "no blank line anywhere" precondition is what keeps an ordinary
    // document's bound cheap. The trailing run past the table (`ar`'s own
    // "supported targets: ..." trailer) is separately recovered below and
    // reattached, since bounding the whole scan would drop it. S-165.
    let flag_start = (prose_bound == lines.len())
        .then(|| (i..lines.len()).find(|&j| starts_attested_headingless_flag_block(&lines, j)))
        .flatten();
    if let Some(start) = flag_start {
        description_bound = description_bound.min(start);
    }
    let table = root_prose::flag_table_start(&lines, i, prose_bound);
    let mut description =
        extract_description(&lines, description_bound, usage_start, i, (table, lead));
    if let Some(start) = flag_start {
        if let Some(tail) = trailing_prose_after_flags_block(&lines, start) {
            description = Some(match description {
                Some(d) => format!("{d}\n\n{tail}"),
                None => tail,
            });
        }
    }
    if let Some(text) =
        builtin_usage::description_after_usage(&lines, labelled_usage_start, tool_name)
    {
        description = Some(match description {
            Some(d) => format!("{text}\n\n{d}"),
            None => text,
        });
    }
    if description.is_none() {
        description = root_prose::indented_lead(&lines);
    }
    if usage_start.is_some() {
        if let Some(text) = root_prose::prose_after_usage(&lines, description_bound) {
            description = Some(match description {
                Some(d) => format!("{d}\n\n{text}"),
                None => text,
            });
        }
    }
    description = with_form_description(description, &form_description);
    description = description.map(|d| preamble::version_banner_last(&d));
    if let Some(description) = description {
        result.description = Some(description);
    }

    let inp = BodyInput {
        raw,
        lines: &lines,
        usage_lines: &usage_lines,
        profile,
        bnf_row_lines,
    };
    // With no usage block, the prose is followed by a table of described
    // invocation blocks whose first block would otherwise be taken as the
    // lead of a heading block. S-239.
    let scan_from =
        block_table_start(&lines, usage_start, description_bound, tool_name).unwrap_or(i);
    let (total_entries, clean_entries) = scan_entries(&inp, tool_name, scan_from, &mut result);

    // A single-dash table row with no genuine placeholder (`memhog`'s
    // `-f mmap is backed by FILE`) reads its own description's first word
    // as a fabricated value and loses the description outright. Repaired
    // before the usage-flag merge below, from the usage line's own glued
    // spelling, so the merge's "let the described version win" rule sees
    // an already-correct, already-described row rather than needing its
    // own exception. See docs/shapes.md S-176.
    recover_bare_word_first_description_word(&mut result.flags, &usage_lines, &lines);
    one_space_row::recover_one_space_descriptions(&mut result.flags, &lines);
    // A `file - log file names` row describes the usage operand. See docs/shapes.md S-182.
    describe_positionals_from_name_rows(&mut result.positionals, &lines);
    fold_separator_row_into_operand(&mut result.flags, &mut result.positionals, &result.usage);
    if let Some(text) = key_value_paragraphs(&result.usage, &lines, tool_name) {
        result.description = Some(match result.description.take() {
            Some(d) => format!("{d}\n\n{text}"),
            None => text,
        });
    }

    // spec [M-15]: mine the usage synopsis for flag spellings too, not just
    // positionals — git's own flags documented only in its usage block
    // (378 of 1,895 `ok` tools fleet-wide had none read at all). Deferred
    // to here so a duplicate spelling can be dropped rather than added a
    // second time. See S-088.
    //
    // Deliberately not `mandible_core::merge_entity_lists`: that function
    // rebuckets every flag in the combined list by identity, which is
    // wrong here since one `Options:`-style block can legitimately list
    // one spelling twice for two forms (du's bare `--time` and valued
    // `--time=WORD`), and rebucketing merged those legitimate pairs and
    // dropped a real description each time. Only a usage-derived flag may
    // be judged redundant; a block-derived flag is never rebucketed,
    // dropped, or altered.
    // Reads `usage_lines` (physical, pre-join), not `result.usage` (the
    // joined display form), deliberately, so the join cannot change what
    // this recovers.
    let mut dropped_usage_flags: Vec<Entity> = Vec::new();
    if !usage_lines.is_empty() {
        dropped_usage_flags = admit_usage_flags(&usage_lines, &mut result);
        usage_word_flags::repair(&usage_lines, raw, &mut result.flags);
        per_form::apply(&usage_lines, &mut result.flags, &mut result.positionals);
        usage_tab_table::attach_descriptions(&usage_lines, &mut result.flags);
        usage_bracket_word_run::repair(&usage_lines, &mut result.flags);
        // A dash-prefixed usage word normally swallowed as the generic
        // "any option" placeholder, or a usage-derived flag already
        // misread as a short flag plus a fabricated value, is repaired or
        // recovered as its own flag when a `<word> can be` line attests
        // it names a real one (S-172).
        if result.flags.len() < MAX_RECOVERED_ENTRIES {
            recover_can_be_placeholder_flags(&usage_lines, &lines, &mut result.flags);
        }
    }

    // Last, over everything both scans produced: the repeated-character
    // flag repair needs the whole flag list to answer its own question.
    // One pass over the document, shared by both repairs below, since
    // each asks the same glued-and-delimited question per flag. See
    // [`GluedTokenIndex`].
    let glued_tokens = GluedTokenIndex::new(raw);
    repair_repeated_character_flags(&mut result.flags, &glued_tokens);
    // The single-dash long-option repair, ordered after the
    // repeated-character pass: that pass consumes `-vv` and friends, so
    // by the time this one runs the repeated-character family is already
    // gone from the fingerprint the two detectors share.
    repair_single_dash_long_options(&mut result.flags, &glued_tokens, raw);
    short_letter_word_family::split_short_letter_word_family(&mut result.flags, raw);
    short_letter_word_family::split_word_on_value_free_short(&mut result.flags, raw);
    short_letter_word_family::fold_valued_example_rows(&mut result.flags, raw);
    // A narrower sibling of the repair above, admitted on its own
    // evidence rather than S-145's table-wide argument (atlas S-172): a
    // table-derived flag whose reconstructed name the tool's own usage
    // line spells as one stand-alone bracketed token.
    repair_usage_attested_single_dash_long(&mut result.flags, &usage_lines);
    recover_avoption_type_column(&mut result.flags);
    // Last because it can only fill what the two above finished naming:
    // descriptions written as free prose paragraphs, not option-table
    // columns.
    backfill_prose_paragraph_descriptions(&mut result.flags, &lines);
    // Last of all: restore a value the single-dash long-option repair
    // cleared, anchored against a run-mate's already-correct value (spec
    // §7's row grammar) — `-help`'s row only qualifies once the repair
    // above has turned it into a single-dash spelling. See S-007.
    result.flags = recover_anchored_values(std::mem::take(&mut result.flags), raw);
    // [S-133] `-tl or --type l`-style rows: fold into one flag with
    // `choices`, gated on the raw ` or ` row's own literal text.
    fold_or_joined_choice_rows(raw, &mut result.flags);
    bullet_values::attach_bullet_value_choices(&mut result.flags);
    attach_description_tail_choices(&mut result.flags);
    value_legend::attach_inline_legends(&mut result.flags);
    valid_values_line::attach(&lines, &mut result.flags);
    spellings_documented_elsewhere::split_spellings_documented_elsewhere(&mut result.flags);
    // A `+word` row's own value column (S-163) is borrowed onto its
    // `-word` sibling when the ordinary repair above could not recover a
    // bare, unbracketed value (Xvfb's own `+extension name` /
    // `-extension name`). See docs/shapes.md S-163.
    result.flags = borrow_plus_word_value_for_dash_sibling(std::mem::take(&mut result.flags));
    // Last of all: an alternation-sigil row's own expansion (S-163) never
    // duplicates or overwrites a spelling an ordinary row already
    // documents (Xvfb's own `-render`). See docs/shapes.md S-163.
    result.flags = resolve_alternation_spelling_collisions(std::mem::take(&mut result.flags), raw);

    usage_word_flags::add_unlisted(dropped_usage_flags, &usage_lines, raw, &mut result.flags);

    // `NAME := { a | b }` behind a usage form's command position (S-258).
    production_commands::apply(&mut result, &lines);

    result.confidence = compute_confidence(total_entries, clean_entries, !result.usage.is_empty());
    result
}

/// A ratio computed from an option-table sample of exactly one row is not
/// a measurement. ssh-keygen's final wrapped usage-continuation line
/// (`-n namespace -s signature_file [-r krl_file] [-O option]`) opens
/// with a dash and gets handed to the flags-block scanner the same way
/// curl's real 13-flag table does, but here there is nothing real to
/// find — one unclean row reads as a confident `0 / 1`, indistinguishable
/// from a real bad parse.
///
/// Folded into a dedicated `0.5` fallback, not the zero-row fallback's
/// `had_usage ? 0.5 : 0.15`: that penalty exists because no structure and
/// no usage line is a stronger bad-parse signal than no structure but a
/// usage line present, which does not apply when real structure — just
/// not enough of it to divide by — was found. Not atlas-worthy (confidence
/// calibration, not a text shape); measured against 2,301 frozen captures,
/// not dated.
const SINGLE_ROW_SAMPLE_CONFIDENCE: f32 = 0.5;

fn compute_confidence(total_entries: usize, clean_entries: usize, had_usage: bool) -> f32 {
    if total_entries == 1 {
        return SINGLE_ROW_SAMPLE_CONFIDENCE;
    }
    if total_entries == 0 {
        return if had_usage { 0.5 } else { 0.15 };
    }
    (clean_entries as f32 / total_entries as f32).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `memhog --help`'s own bytes, byte-exact: an unlabelled synopsis
    /// whose flag rows carry no column gap. The required `size`
    /// positional and the flattened optional `policy`/`nodeset` pair
    /// (design §7 Tier B rule 17), `-f`'s real value and description,
    /// `-H`'s real description with no fabricated value, `-r`'s
    /// already-correct `NUM` (S-172) now described too. `Policies:` is
    /// not flag-shaped, so it still reaches the root description as well
    /// as `policy`'s own `choices` — harmless, never a genuine loss. See
    /// docs/shapes.md S-165, S-176, S-177, and corpus/memhog/2.0.18.
    #[test]
    fn memhog_flags_positionals_and_root_description_all_land_correctly() {
        let raw = concat!(
            "memhog [-fFILE] [-rNUM] [-H] size[kmg] [policy [nodeset]]\n",
            "-f mmap is backed by FILE\n",
            "-rNUM repeat memset NUM times\n",
            "-H disable transparent hugepages\n",
            "Policies: preferred-many local interleave membind preferred default\n",
        );
        let parsed = parse_named(raw, "memhog");
        assert_eq!(
            parsed.description.as_deref(),
            Some("Policies: preferred-many local interleave membind preferred default"),
            "only the non-flag-shaped Policies line reaches the root description"
        );
        assert_eq!(
            parsed
                .positionals
                .iter()
                .map(|p| (p.primary_name().to_string(), p.required))
                .collect::<Vec<_>>(),
            vec![
                ("size".to_string(), true),
                ("policy".to_string(), false),
                ("nodeset".to_string(), false),
            ]
        );
        let policy = parsed
            .positionals
            .iter()
            .find(|p| p.primary_name() == "policy")
            .expect("policy positional");
        assert_eq!(
            policy
                .choices
                .iter()
                .map(|c| c.name.as_str())
                .collect::<Vec<_>>(),
            vec![
                "preferred-many",
                "local",
                "interleave",
                "membind",
                "preferred",
                "default"
            ]
        );
        let f = parsed
            .flags
            .iter()
            .find(|f| f.short() == Some('f'))
            .expect("-f");
        assert_eq!(f.value_name.as_deref(), Some("FILE"));
        assert_eq!(
            f.description.as_ref().map(Text::as_str),
            Some("mmap is backed by FILE")
        );
        let r = parsed
            .flags
            .iter()
            .find(|f| f.short() == Some('r'))
            .expect("-r");
        assert_eq!(r.value_name.as_deref(), Some("NUM"));
        assert_eq!(r.value_kind, ValueKind::Required);
        assert_eq!(
            r.description.as_ref().map(Text::as_str),
            Some("repeat memset NUM times")
        );
        let h = parsed
            .flags
            .iter()
            .find(|f| f.short() == Some('H'))
            .expect("-H");
        assert_eq!(h.value_name, None);
        assert_eq!(h.value_kind, ValueKind::None);
        assert_eq!(
            h.description.as_ref().map(Text::as_str),
            Some("disable transparent hugepages")
        );
        assert_eq!(parsed.usage.len(), 1);
        assert_eq!(
            parsed.usage[0].as_str(),
            "memhog [-fFILE] [-rNUM] [-H] size[kmg] [policy [nodeset]]"
        );
    }

    /// `lvcreate --help`'s own bytes, byte-exact: every invocation form
    /// reaches `usage` as its own alternative, and the tab-indented option
    /// rows beneath each form carry that form's own prose sentence as
    /// their group, not an invented heading built from the invocation line
    /// itself. See docs/shapes.md S-137.
    #[test]
    fn lvcreate_invocation_forms_each_reach_usage_and_keep_their_own_prose_group() {
        let parsed = parse_named(LVCREATE_HELP, "lvcreate");
        assert_eq!(
            parsed.usage.len(),
            17,
            "expected every invocation form in usage, got {:?}",
            parsed.usage
        );
        // The very first form is a real usage form too, not the folded
        // string the unlabelled-synopsis entry point would otherwise
        // build by absorbing its own tab-indented option rows.
        assert_eq!(
            parsed.usage[0].as_str(),
            "lvcreate -L|--size Size[m|UNIT] VG"
        );
        assert!(
            parsed.flags.iter().all(|f| !f
                .group
                .as_deref()
                .is_some_and(|g| g.starts_with("lvcreate"))),
            "a flag group was built from the invocation line itself: {:?}",
            parsed.flags
        );
        // The first form's own flag reaches the tree grouped under its
        // own prose sentence, exactly as every later form's does.
        let linear_extents = parsed.flags.iter().find(|f| {
            f.long() == Some("extents") && f.group.as_deref() == Some("Create a linear LV.")
        });
        assert!(
            linear_extents.is_some(),
            "the first form's own --extents lost its group: {:?}",
            parsed.flags
        );
        assert!(
            parsed.flags.iter().all(|f| !f
                .group
                .as_deref()
                .is_some_and(|g| g.starts_with("lvcreate"))),
            "a flag group was built from the invocation line itself: {:?}",
            parsed.flags
        );
        let mirrorlog = flag_named(&parsed, "mirrorlog");
        assert_eq!(
            mirrorlog.group.as_deref(),
            Some("Create a raid1 or mirror LV.")
        );
        // The three-physical-line cachevol/cachedevice form: the prose
        // above it wraps, and the whole sentence, joined, becomes the
        // group — nowhere else could it land, and it must not vanish.
        let cachesize = parsed
            .flags
            .iter()
            .find(|f| {
                f.long() == Some("cachesize")
                    && f.group
                        .as_deref()
                        .is_some_and(|g| g.contains("cachevol created from"))
            })
            .unwrap_or_else(|| panic!("flags: {:?}", parsed.flags));
        assert_eq!(
            cachesize.group.as_deref(),
            Some(
                "Create a new LV, then attach a cachevol created from the specified cache \
                 device, which converts the new LV to type cache."
            )
        );
    }

    /// `pvchange --help`'s own bytes, byte-exact: its first invocation
    /// form is labeled by a genuine prose sentence but its own
    /// continuation is a parenthesized alternation group, a shape only
    /// the unlabelled-synopsis fold understands. S-137's exclusion must
    /// not defer this form to the per-heading path, which would drop its
    /// flags outright rather than relabel them. See docs/shapes.md S-137.
    #[test]
    fn pvchange_paren_group_form_keeps_every_flag_despite_its_own_label() {
        let parsed = parse_named(PVCHANGE_HELP, "pvchange");
        for long in ["allocatable", "uuid", "addtag", "deltag", "metadataignore"] {
            assert!(
                parsed.flags.iter().any(|f| f.long() == Some(long)),
                "--{long} missing: {:?}",
                parsed.flags
            );
        }
    }

    // --- compute_confidence's one-row-sample fallback -------------------

    /// Pins all four `total_entries == 1` combinations. A single row is
    /// uninformative regardless of clean/dirty or usage-line presence, so
    /// all four land at `SINGLE_ROW_SAMPLE_CONFIDENCE`.
    #[test]
    fn a_single_row_sample_is_uninformative_regardless_of_usage_or_cleanliness() {
        assert_eq!(compute_confidence(1, 0, true), SINGLE_ROW_SAMPLE_CONFIDENCE);
        assert_eq!(compute_confidence(1, 1, true), SINGLE_ROW_SAMPLE_CONFIDENCE);
        assert_eq!(
            compute_confidence(1, 0, false),
            SINGLE_ROW_SAMPLE_CONFIDENCE
        );
        assert_eq!(
            compute_confidence(1, 1, false),
            SINGLE_ROW_SAMPLE_CONFIDENCE
        );
    }

    /// The zero-row fallback is untouched by the one-row fix: it still
    /// carries its own usage-line penalty (long-standing, calibrated
    /// behavior, not this fix's to move).
    #[test]
    fn a_zero_row_sample_keeps_its_usage_line_penalty() {
        assert_eq!(compute_confidence(0, 0, true), 0.5);
        assert_eq!(compute_confidence(0, 0, false), 0.15);
    }

    /// A real sample (two or more rows) is untouched: still a plain
    /// ratio, not folded into either fallback. `find`'s real shape (19
    /// rows, 2 clean) must keep dividing.
    #[test]
    fn a_two_or_more_row_sample_still_divides() {
        assert!((compute_confidence(19, 2, true) - (2.0 / 19.0)).abs() < 1e-6);
        assert_eq!(compute_confidence(4, 4, false), 1.0);
        assert_eq!(compute_confidence(4, 0, false), 0.0);
    }

    #[test]
    fn tar_main_operation_mode_group_recovered() {
        let parsed = parse(TAR_HELP);
        let create = parsed.flags.iter().find(|f| f.long() == Some("create"));
        assert!(
            create.is_some(),
            "expected --create among {:?}",
            parsed.flags.iter().map(|f| f.long()).collect::<Vec<_>>()
        );
        assert_eq!(
            create.unwrap().group.as_deref(),
            Some("Main operation mode:")
        );
    }

    #[test]
    fn tar_flag_with_short_and_description() {
        let parsed = parse(TAR_HELP);
        let create = parsed
            .flags
            .iter()
            .find(|f| f.long() == Some("create"))
            .unwrap();
        assert_eq!(create.short(), Some('c'));
        assert!(create
            .description
            .as_ref()
            .unwrap()
            .as_str()
            .contains("create a new archive"));
    }

    #[test]
    fn tar_multiline_description_is_joined() {
        let parsed = parse(TAR_HELP);
        let occurrence = parsed
            .flags
            .iter()
            .find(|f| f.long() == Some("occurrence"))
            .unwrap();
        let desc = occurrence.description.as_ref().unwrap().as_str();
        assert!(desc.contains("NUMBERth occurrence"), "{desc:?}");
        assert!(
            desc.contains("conjunction with one of the subcommands"),
            "{desc:?}"
        );
    }

    /// A long-only flag indented deeper than its short-form siblings must
    /// still be recovered as its own flag.
    #[test]
    fn tar_long_only_flag_at_deeper_indent_is_its_own_flag() {
        let parsed = parse(TAR_HELP);
        let delete = parsed.flags.iter().find(|f| f.long() == Some("delete"));
        assert!(
            delete.is_some(),
            "expected --delete among {:?}",
            parsed.flags.iter().map(|f| f.long()).collect::<Vec<_>>()
        );
        assert_eq!(
            delete.unwrap().description.as_ref().unwrap().as_str(),
            "delete from the archive (not on mag tapes!)"
        );
    }

    /// A short-form flag after a run of long-only flags at a shallower
    /// indent (tar's `-m, --touch`) must not be misread as a dedent back
    /// to heading level.
    #[test]
    fn tar_short_flag_after_long_only_run_is_recovered() {
        let parsed = parse(TAR_HELP);
        let touch = parsed.flags.iter().find(|f| f.long() == Some("touch"));
        assert!(
            touch.is_some(),
            "expected --touch among {:?}",
            parsed.flags.iter().map(|f| f.long()).collect::<Vec<_>>()
        );
        assert_eq!(touch.unwrap().short(), Some('m'));
    }

    #[test]
    fn tar_examples_section_does_not_produce_fake_subcommands() {
        let parsed = parse(TAR_HELP);
        assert!(
            !parsed.subcommands.iter().any(|c| c.name == "tar"),
            "Examples: section should not produce a fake 'tar' subcommand: {:?}",
            parsed
                .subcommands
                .iter()
                .map(|c| &c.name)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn tar_has_reasonable_confidence() {
        let parsed = parse(TAR_HELP);
        assert!(
            parsed.confidence > 0.5,
            "confidence was {}",
            parsed.confidence
        );
    }

    /// tar has no `Commands:`-shaped heading anywhere, so the only
    /// correct answer is zero subcommands. See S-013.
    #[test]
    fn tar_produces_zero_subcommands() {
        let parsed = parse(TAR_HELP);
        assert!(
            parsed.subcommands.is_empty(),
            "expected zero subcommands, got {:?}",
            parsed
                .subcommands
                .iter()
                .map(|c| &c.name)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn empty_input_yields_low_confidence_and_no_panic() {
        let parsed = parse("");
        assert!(parsed.confidence < 0.5);
        assert!(parsed.flags.is_empty());
    }

    /// dd/less/sed/find have no real subcommands; each carries one of the
    /// specific shapes that used to fabricate them. See S-013.
    #[test]
    fn dd_less_sed_find_all_produce_zero_subcommands() {
        for (name, raw) in [
            ("dd", DD_HELP),
            ("less", LESS_HELP),
            ("sed", SED_HELP),
            ("find", FIND_HELP),
        ] {
            let parsed = parse(raw);
            assert!(
                parsed.subcommands.is_empty(),
                "{name}: expected zero subcommands, got {:?}",
                parsed
                    .subcommands
                    .iter()
                    .map(|c| &c.name)
                    .collect::<Vec<_>>()
            );
        }
    }

    /// A multi-byte character positioned so byte offset 6 falls inside it
    /// used to panic `&t[..6]` with "not a char boundary"; must degrade
    /// gracefully instead.
    #[test]
    fn multibyte_characters_near_the_start_of_output_do_not_panic() {
        // U+2588 ('█') spans bytes 5..8, so byte offset 6 falls inside it.
        let raw =
            "12345█ some line\nUsage: weirdtool [OPTIONS]\n\n  -x, --example   an example flag\n";
        let parsed = parse(raw); // must not panic
        assert!(
            !parsed.usage.is_empty(),
            "should still recover the usage line: {parsed:?}"
        );
    }

    #[test]
    fn multibyte_characters_with_no_usage_line_do_not_panic() {
        // Also exercise the path with no "usage:" line at all, and with
        // multi-byte content positioned at various points.
        let raw = "日本語のヘルプ出力\n\n  --flag   description\n";
        let parsed = parse(raw); // must not panic
        let _ = parsed;
    }

    /// instmodsh's own repeated banner recovered 58,663 duplicate-name
    /// subcommands before this cap. Same-named entries must collapse to
    /// one, and the total accepted must stay bounded. See S-072.
    #[test]
    fn repeated_identical_banner_does_not_explode_into_duplicate_subcommands() {
        // Non-blocking timing signal only (docs/design.md decision D3): wall-clock
        // on shared hardware is a statement about the machine, not the
        // parser, so it never flips a correctness gate. `TIMING_BUDGET` is
        // set well above every observed run so only a genuine O(n^2)
        // regression prints a warning. The real assertion is the
        // subcommand count below.
        const TIMING_BUDGET: std::time::Duration = std::time::Duration::from_secs(10);

        let block = "Available commands are:\n   l            - List all installed modules\n   q            - Quit the program\n\n";
        let raw = block.repeat(20_000);
        let start = std::time::Instant::now();
        let parsed = parse(&raw);
        let elapsed = start.elapsed();
        if elapsed > TIMING_BUDGET {
            eprintln!(
                "warning: parsing a repetitive input took {elapsed:?}, exceeding the \
                 {TIMING_BUDGET:?} non-blocking budget — likely a real regression rather \
                 than machine noise; investigate before dismissing"
            );
        }
        assert_eq!(
            parsed.subcommands.len(),
            2,
            "expected exactly one 'l' and one 'q', got {:?}",
            parsed
                .subcommands
                .iter()
                .map(|c| &c.name)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn entry_recovery_is_capped_even_when_every_entry_is_distinct() {
        let mut raw = String::from("Commands:\n");
        for i in 0..(MAX_RECOVERED_ENTRIES + 500) {
            raw.push_str(&format!("   cmd{i}   does a thing\n"));
        }
        let parsed = parse(&raw);
        assert!(
            parsed.subcommands.len() <= MAX_RECOVERED_ENTRIES,
            "got {} subcommands, expected at most {}",
            parsed.subcommands.len(),
            MAX_RECOVERED_ENTRIES
        );
    }

    #[test]
    fn is_command_name_shaped_rejects_prose_and_placeholders() {
        assert!(is_command_name_shaped("commit"));
        assert!(is_command_name_shaped("http-push"));
        assert!(is_command_name_shaped("sha3-256"));
        assert!(!is_command_name_shaped("treat them as errors"));
        assert!(!is_command_name_shaped("BYTES"));
        assert!(!is_command_name_shaped(""));
        assert!(!is_command_name_shaped("42start"));
    }

    // --- issue #77: obscured-`Examples:` fence edges ---------------------

    /// Edge 1: a positively-attested flag section indented deeper than
    /// the obscured marker must still be recoverable — the fence's only
    /// historical exits were a dedent or a section at exactly the
    /// marker's indent. See S-071.
    #[test]
    fn obscured_fence_admits_a_deeper_attested_flag_section() {
        let raw = "\
This tool does many useful things for the busy user.
  Examples:
    widget run --now
      runs immediately without prompting
    widget stop
      halts all processing at once
    Options:
      --now      run immediately without prompting
      --stop     halt all processing at once
";
        let parsed = parse(raw);
        let names: Vec<_> = parsed.flags.iter().map(|f| f.long()).collect();
        assert!(
            parsed.flags.iter().any(|f| f.long() == Some("now")),
            "expected --now among {names:?}"
        );
        assert!(
            parsed.flags.iter().any(|f| f.long() == Some("stop")),
            "expected --stop among {names:?}"
        );
    }

    /// Edge 1: the same widened exit admits a headingless flag block — no
    /// heading vocabulary is possible, so the row-count floor alone is
    /// the evidence. See S-071.
    #[test]
    fn obscured_fence_admits_a_deeper_headingless_flag_block() {
        let raw = "\
This tool does many useful things for the busy user.
  Examples:
    widget run --now
      runs immediately without prompting
    --now      run immediately without prompting
    --stop     halt all processing at once
";
        let parsed = parse(raw);
        assert!(
            parsed.flags.iter().any(|f| f.long() == Some("now")),
            "expected --now among {:?}",
            parsed.flags.iter().map(|f| f.long()).collect::<Vec<_>>()
        );
        assert!(
            parsed.flags.iter().any(|f| f.long() == Some("stop")),
            "expected --stop among {:?}",
            parsed.flags.iter().map(|f| f.long()).collect::<Vec<_>>()
        );
    }

    /// Edge 2: the fence's close must restore whatever `in_ignorable_section`
    /// held before it opened, not clear it outright — a real outer
    /// `EXAMPLES:` heading's own suppression must survive an inner
    /// obscured fence closing on a dedent. See S-071.
    #[test]
    fn obscured_fence_close_restores_rather_than_clears_suppression() {
        let raw = "\
EXAMPLES:

This tool does many useful things for the busy user.
  Examples:
widget -x
  run example x
";
        let parsed = parse_named(raw, "widget");
        assert!(
            !parsed.flags.iter().any(|f| f.short() == Some('x')),
            "fence close must not fabricate -x from the example: {:?}",
            parsed
                .flags
                .iter()
                .map(|f| (f.short(), f.long()))
                .collect::<Vec<_>>()
        );
    }

    /// Edge 3: the obscured-marker fence trigger must be stricter than
    /// `is_ignorable_heading` — heading-shaped and colon-terminated, not
    /// merely "starts with 'example'". A mid-document `Report bugs to
    /// <address>.` sentence must never open the whole-region fence. See
    /// S-071.
    #[test]
    fn obscured_fence_trigger_requires_heading_shape() {
        let raw = "\
This tool supports many commands for the busy user.
  Report bugs to <maintainer@example.com>.
  start   begin processing
  stop    end processing
";
        let parsed = parse(raw);
        let names: Vec<_> = parsed.subcommands.iter().map(|c| &c.name).collect();
        assert!(
            parsed.subcommands.iter().any(|c| c.name == "start"),
            "expected 'start' among {names:?}"
        );
        assert!(
            parsed.subcommands.iter().any(|c| c.name == "stop"),
            "expected 'stop' among {names:?}"
        );
    }

    #[test]
    fn mentions_commands_word_matches_whole_word_only() {
        assert!(mentions_commands_word("Commands:"));
        assert!(mentions_commands_word("Available Commands:"));
        assert!(mentions_commands_word(
            "These are common Git commands used in various situations:"
        ));
        assert!(mentions_commands_word("SUBCOMMANDS"));
        // "recommends" contains the substring "commands" but is not the
        // word "commands" — must not false-positive on substring match.
        assert!(!mentions_commands_word("This tool recommends caution."));
    }

    // --- the "operations" heading vocabulary (llvm-ar operations table) ---

    #[test]
    fn mentions_operations_word_matches_whole_word_only() {
        assert!(mentions_operations_word("OPERATIONS:"));
        assert!(mentions_operations_word("Main operation modes:"));
        // "operational" contains the substring "operation" but is not the
        // word "operation" — must not false-positive on substring match.
        assert!(!mentions_operations_word("Operational readiness report:"));
    }

    /// llvm-ar's `OPERATIONS:` table, byte-shaped from
    /// corpus/llvm-ar-18/18.1.3. See S-022.
    #[test]
    fn llvm_ar_operations_table_recovered_as_subcommands() {
        let raw = concat!(
            "USAGE: llvm-ar [options] [-]<operation>[modifiers] [relpos] [count] <archive> [files]\n",
            "\n",
            "OPERATIONS:\n",
            "  d - delete [files] from the archive\n",
            "  m - move [files] in the archive\n",
            "  p - print contents of [files] found in the archive\n",
            "  q - quick append [files] to the archive\n",
            "  r - replace or insert [files] into the archive\n",
            "  s - act as ranlib\n",
            "  t - display list of files in archive\n",
            "  x - extract [files] from the archive\n",
        );
        let parsed = parse_named(raw, "llvm-ar");
        let names: Vec<&str> = parsed.subcommands.iter().map(|c| c.name.as_str()).collect();
        for op in ["d", "m", "p", "q", "r", "s", "t", "x"] {
            assert!(names.contains(&op), "missing operation {op:?}: {names:?}");
        }
        let delete = parsed.subcommands.iter().find(|c| c.name == "d").unwrap();
        assert_eq!(
            delete.summary.as_ref().map(|t| t.as_str()),
            Some("delete [files] from the archive")
        );
        // heading_attested since the heading text itself said
        // "OPERATIONS:", which spec §6 rule 0 gates probe eligibility on.
        assert!(
            parsed.subcommands.iter().all(|c| c.heading_attested),
            "an operation letter under a recognized OPERATIONS: heading \
             must be heading_attested: {:?}",
            parsed.subcommands
        );
    }

    /// mount's own `Operations:` heading introduces an ordinary flags
    /// table false positive: `flags_block_start` must claim it before
    /// `is_recognized_command_heading` is ever consulted. See S-022.
    #[test]
    fn flags_shaped_operations_heading_yields_no_subcommands() {
        let raw = concat!(
            "Operations:\n",
            " -B, --bind              mount a subtree somewhere else (same as -o bind)\n",
            " -M, --move              move a subtree to some other place\n",
            " -R, --rbind             mount a subtree and all submounts somewhere else\n",
        );
        let parsed = parse_named(raw, "mount");
        assert!(
            parsed.subcommands.is_empty(),
            "a flags table under an 'Operations:' heading must not become \
             subcommands: {:?}",
            parsed
                .subcommands
                .iter()
                .map(|c| c.name.clone())
                .collect::<Vec<_>>()
        );
        for spelling in ["bind", "move", "rbind"] {
            assert!(
                parsed.flags.iter().any(|f| f.long() == Some(spelling)),
                "missing --{spelling} in {:?}",
                parsed.flags
            );
        }
    }
}
