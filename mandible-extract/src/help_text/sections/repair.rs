//! Post-hoc repairs applied to a recovered flag list: the repeated-character
//! shape (`-v`/`-vv`) and the single-dash long-option shape (`-help`,
//! `-number=N`), plus the glued-token index both consult for evidence.

use super::*;

/// Re-read every `-vv`-shaped flag in `flags` as the multi-character
/// single-dash option it is, instead of its first character carrying a
/// required value. `bpftrace`'s `-v`/`-vv` pair (two different
/// descriptions) otherwise lands as `-v` twice, each holding one copy
/// of its own letter. See docs/shapes.md S-035.
///
/// Rewritten when all hold: short spelling, no long name, `Required`
/// value; the value is the short character repeated
/// ([`value_repeats_short`]); another flag in the same node is the bare
/// boolean spelling of the same character
/// ([`documents_bare_boolean`]) — the whole safety argument, and why
/// this is a post-pass rather than a [`parse_flag_spec`] change, since
/// nothing about the token alone tells `-vv` apart from `lessecho`'s
/// genuine `-nn` flag; and the reconstructed token occurs glued and
/// delimited in the raw text ([`token_occurs_glued`]).
///
/// Deliberate false negative: a repeated-character flag whose bare form
/// the tool never writes on its own row (`strace`'s `[-DDD]`) stays
/// split, since the only evidence that would admit it is the shape
/// `lessecho`'s `-nn` also has.
pub(super) fn repair_repeated_character_flags(
    flags: &mut [Entity],
    glued_tokens: &GluedTokenIndex<'_>,
    raw: &str,
) {
    let lines: Vec<&str> = raw.lines().collect();
    let table = single_dash_long_table(&lines);
    let leading = LeadingTokenIndex::new(&lines);
    let booleans: Vec<char> = flags
        .iter()
        .filter(|f| f.value_kind == ValueKind::None)
        .filter_map(|f| f.short())
        .collect();
    for flag in flags.iter_mut() {
        let Some(short) = flag.short() else { continue };
        if flag.long().is_some() || flag.value_kind != ValueKind::Required {
            continue;
        }
        let Some(value) = flag.value_name.as_deref() else {
            continue;
        };
        if !value_repeats_short(short, value) {
            continue;
        }
        if !booleans.contains(&short) {
            continue;
        }
        let token = format!("-{short}{value}");
        if !glued_tokens.contains(&token) {
            continue;
        }
        // Whole run becomes one single-dash long spelling; name held
        // bare, `Dashes::Single` puts the dash on at display time.
        flag.spellings = vec![Spelling::single_dash(&token[1..])];
        // A table row's own spaced value (`-cc int`) is this flag's.
        let spaced = (table && is_table_leading_token(&lines, &leading, &token))
            .then(|| spaced_bare_word_value(&lines, &own_rows(&lines, &leading, &token, flag)))
            .flatten();
        flag.value_kind = spaced.as_ref().map_or(ValueKind::None, |v| v.1);
        flag.value_name = spaced.map(|v| v.0);
    }
}

/// True when `value` is one or more copies of `short` and nothing else
/// (`-vv` stores `"v"`, `strace`'s `[-DDD]` stores `"DD"`). The
/// emptiness guard matters: an empty `Required` value would otherwise
/// pass `chars().all(..)` vacuously. Case-sensitive: `-vV` is two flags
/// glued, not one repeated.
pub(super) fn value_repeats_short(short: char, value: &str) -> bool {
    !value.is_empty() && value.chars().all(|c| c == short)
}

/// What "word-shaped" means on either side of a glued token, for both
/// [`token_occurs_glued`] and [`GluedTokenIndex`] — one definition, so the
/// index and the scan cannot drift apart.
pub(super) fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// True when `candidate` occurs in `raw` as an isolated token: nothing
/// word-shaped immediately before or after it. The twin of
/// `xtask::existence::spelling_occurs`: `value_name` alone can't tell
/// `-vv` from `-v v`, only the raw text can. Char-indexed, never a
/// byte-offset slice (AGENTS.md).
///
/// The definition, not the hot path: [`GluedTokenIndex`] answers the
/// same question in one pass and is what both repairs call; this form
/// stays as the readable statement and as the fallback for the one
/// candidate shape the index cannot key.
pub(super) fn token_occurs_glued(raw: &str, candidate: &str) -> bool {
    let hay: Vec<char> = raw.chars().collect();
    let needle: Vec<char> = candidate.chars().collect();
    if needle.is_empty() || hay.len() < needle.len() {
        return false;
    }
    (0..=(hay.len() - needle.len())).any(|start| {
        let end = start + needle.len();
        hay[start..end] == needle[..]
            && (start == 0 || !is_word_char(hay[start - 1]))
            && (end == hay.len() || !is_word_char(hay[end]))
    })
}

/// One document's answer to every [`token_occurs_glued`] question the
/// two flag repairs will ask of it, built in one pass. Exists because
/// scanning the whole document per candidate (`O(candidates x
/// document)`) measured ~1.4s to 3.2s on `ffplay`'s 752 KB help text
/// once single-dash long-option work widened the candidate set.
///
/// Indexes every maximal run of word characters ([`is_word_char`]),
/// keyed by the run's text; a lookup hashes the candidate's leading
/// run. Works because a candidate always opens on a word character, so
/// a match's leading run is exactly a run in the index — for an
/// all-word candidate (`-help`, `-vv`) a maximal run *is* both boundary
/// conditions, so the hash lookup alone answers it. A candidate with a
/// trailing non-word character (`-foffload=<targets>`) needs the
/// remainder checked against text after each run occurrence, hence
/// offsets rather than a set.
pub(super) struct GluedTokenIndex<'a> {
    /// The document this was built from, for the fallback in
    /// [`GluedTokenIndex::contains`].
    raw: &'a str,
    /// Every maximal run of word characters in `raw`, keyed by the run's
    /// text and valued by the byte offset just past each occurrence of it.
    runs: std::collections::HashMap<&'a str, Vec<usize>>,
}

impl<'a> GluedTokenIndex<'a> {
    /// One pass over `raw`, cutting at every word/non-word boundary.
    /// Offsets come from `char_indices`, so every slice is at a
    /// character boundary by construction, taken through `get` (never
    /// panics) per AGENTS.md's rule against byte-offset slicing.
    pub(super) fn new(raw: &'a str) -> Self {
        let mut runs: std::collections::HashMap<&'a str, Vec<usize>> =
            std::collections::HashMap::new();
        let mut open: Option<usize> = None;
        for (offset, ch) in raw.char_indices() {
            if is_word_char(ch) {
                open.get_or_insert(offset);
            } else if let Some(begin) = open.take() {
                if let Some(run) = raw.get(begin..offset) {
                    runs.entry(run).or_default().push(offset);
                }
            }
        }
        // A run that reaches the end of the document closes there.
        if let Some(begin) = open {
            if let Some(run) = raw.get(begin..) {
                runs.entry(run).or_default().push(raw.len());
            }
        }
        Self { raw, runs }
    }

    /// Exactly [`token_occurs_glued`]`(self.raw, candidate)`, without
    /// re-reading the document.
    fn contains(&self, candidate: &str) -> bool {
        let head = candidate
            .find(|c| !is_word_char(c))
            .unwrap_or(candidate.len());
        // A non-word-opening candidate has no leading run to key on;
        // both callers ask about `-`-led tokens so this is unreached in
        // practice, but the fallback is cheaper than narrowing the type.
        if head == 0 {
            return token_occurs_glued(self.raw, candidate);
        }
        let (run, rest) = candidate.split_at(head);
        let Some(ends) = self.runs.get(run) else {
            return false;
        };
        if rest.is_empty() {
            // The key matched a maximal run, so both boundary conditions
            // already hold.
            return true;
        }
        ends.iter().any(|&end| {
            self.raw
                .get(end..)
                .and_then(|after| after.strip_prefix(rest))
                .is_some_and(|tail| !tail.chars().next().is_some_and(is_word_char))
        })
    }
}

/// Fewest characters a swallowed tail must carry before it's read as the
/// rest of a single-dash long option's name. Two: at one character the
/// shape is genuinely ambiguous (`rpcgen`'s `-Ss`, `xxd`'s `-ps`), and
/// roughly half that population is a correct parse of a real
/// character-argument flag instead. Deliberate lost recall. Same figure
/// as `xtask::single_dash_long::MIN_SWALLOWED_CHARS`.
pub(super) const MIN_SWALLOWED_NAME_CHARS: usize = 2;

/// Re-read every `-help`-shaped option-table row as the single-dash long
/// option it is, instead of its own first character carrying a required
/// value. `qemu-arm64-static`'s `-help` otherwise becomes `-h` plus the
/// value `"elp"`, alongside genuinely correct spaced-value rows such as
/// `-g port` on adjacent lines. See docs/shapes.md S-035.
///
/// Rewritten when all seven hold: option-table-sourced
/// ([`Source::HelpText`], never `HelpTextSynopsis`); short spelling, no
/// long name, `Required` value; the swallowed text's name half (before
/// the first `=`, via [`split_glued_value`]) is option-name-shaped
/// ([`is_option_name_tail`]); that name half is at least
/// [`MIN_SWALLOWED_NAME_CHARS`] characters; the reconstructed name
/// token is uniformly lowercase ([`token_is_uniformly_lowercase`]), or
/// one of two narrower exceptions admits an uppercase-carrying token —
/// the whole safety argument, since the GCC/Clang glued-value
/// convention (`gcc -DMACRO`, `cc -oOUTFILE`) is otherwise
/// indistinguishable by shape, and is separated only by case (an
/// uppercase flag letter vs. a lowercase word), measured over the
/// *whole* token so `-oOUTFILE`'s lowercase flag letter doesn't slip
/// through; the tail is not the repeated-character family (condition 6,
/// handed off to [`repair_repeated_character_flags`]); and the
/// reconstructed token (name and glued value) occurs glued and
/// delimited in the raw text ([`token_occurs_glued`]).
///
/// The exceptions to uniform lowercase: a value spaced one column after
/// the name ([`spaced_value_placeholder`], `-Xassembler <arg>`, atlas
/// S-117), and any row belonging to a single-dash-long table
/// ([`single_dash_long_table`], atlas S-145) — a table whose rows are
/// column-0 `-word` spellings and which carries no `--long` row
/// anywhere, so the GCC/Clang glued-value convention (which always
/// documents `--help`/`--version` somewhere) can never qualify. A table
/// row is admitted whatever its length and whatever its case, replacing
/// the narrower S-139 rule that only shared tables were on this row's
/// own lowercase-led prefix with a sibling (`-noI`/`-noId`/`-noD` all
/// sharing `"no"`): every S-139 table also passes the table test, so
/// nothing is lost by the wider rule replacing the narrower one.
///
/// A glued `=value` half (`dbiprof`'s `-number=N`) is split at the `=`
/// and, when present, kept on the resulting flag (`-foffload` stays
/// value-taking, named `<targets>`) rather than folded into the name
/// test — admitting `=` into [`is_option_name_tail`] would also admit
/// `-E var=value`. `_` counts as a name character (a word separator,
/// the same job `-` does): `ffplay`/`ffprobe` are 97% of the underscore
/// population, and every recovered name occurs as the leading token of
/// a row the tool itself writes.
///
/// A spaced value that was already swallowed before this repair runs
/// (`-cpu model`'s `model`) is not recovered — the flag becomes the
/// correct boolean `-cpu` rather than keeping a fabricated value, the
/// same trade [`repair_repeated_character_flags`] makes for `-vv`.
///
/// Deliberately unclaimed, same as the `xtask` oracle: uppercase-led
/// long options (`-Wall`), `ip`'s bracketed abbreviations
/// (`-h[uman-readable]`), tails carrying layout punctuation
/// (`sg_emc_trespass`'s `-hr:`), and one-character tails.
pub(super) fn repair_single_dash_long_options(
    flags: &mut [Entity],
    glued_tokens: &GluedTokenIndex<'_>,
    raw: &str,
) {
    // Computed once: whether this document's own option rows ever
    // introduce a row with `--`. See [`single_dash_long_table`].
    let lines: Vec<&str> = raw.lines().collect();
    let table_rule_applies = single_dash_long_table(&lines);
    let leading = LeadingTokenIndex::new(&lines);
    for flag in flags.iter_mut() {
        // 1. Option-table-sourced, never synopsis.
        if !flag.provenance.sources.contains(&Source::HelpText)
            || flag.provenance.sources.contains(&Source::HelpTextSynopsis)
        {
            continue;
        }
        // 2. A bare short flag carrying a required value.
        let Some(short) = flag.short() else { continue };
        if flag.long().is_some() || flag.value_kind != ValueKind::Required {
            continue;
        }
        let Some(tail) = flag.value_name.as_deref() else {
            continue;
        };
        // 3a. Split at the first `=` ([`split_glued_value`]); without one
        //     the name half is the whole tail.
        let Some((name_tail, glued_value)) = split_glued_value(tail) else {
            continue;
        };
        // 3. The name half is option-name-shaped.
        if !is_option_name_tail(name_tail) {
            continue;
        }
        let name_token = format!("-{short}{name_tail}");
        // 6. Not the repeated-character family, which is the other repair's,
        //    unless the row is a table row of its own (`-ss pos`).
        let table_row = table_rule_applies && is_table_leading_token(&lines, &leading, &name_token);
        if !table_row && value_repeats_short(short, tail) {
            continue;
        }
        // A single-dash-long table admits its own row whatever its
        // length and whatever its case (S-145); every other row still
        // needs enough *name* to be a name rather than a character
        // argument (4), since outside a table a one-character tail is
        // genuinely ambiguous (`rpcgen`'s `-Ss`, `xxd`'s `-ps`).
        if !table_row && name_tail.chars().count() < MIN_SWALLOWED_NAME_CHARS {
            continue;
        }
        // 5. Uniformly lowercase, a table row (S-145), or the narrower
        //    exception: the row's own spacing shows the value is spaced
        //    rather than glued (`-Xassembler <arg>`, atlas S-117).
        //    `spaced_value_placeholder` reads the whole document per
        //    call, so it is gated the same as the case check below:
        //    never run for a uniformly lowercase name outside a table,
        //    the bulk of the fleet. A table row's own lowercase name
        //    (`-mem <size>`, `-comp <comp>`) still reads it.
        let uniformly_lowercase = token_is_uniformly_lowercase(&name_token);
        let spaced_value = (table_row || !uniformly_lowercase)
            .then(|| {
                if table_row {
                    let own_rows: Vec<&str> = own_rows(&lines, &leading, &name_token, flag)
                        .into_iter()
                        .map(|i| lines[i])
                        .collect();
                    spaced_value_placeholder(&own_rows.join("\n"), &name_token)
                } else {
                    spaced_value_placeholder(raw, &name_token)
                }
            })
            .flatten()
            // A table row's own bare-word placeholder (S-157, `-audit int`,
            // `-Xstrategy strategy1,...,strategyN`): only inside a table,
            // where no `--long` row exists to make a bare word ambiguous
            // with the GCC/Clang glued-value convention's own description.
            .or_else(|| {
                table_row
                    .then(|| {
                        spaced_bare_word_value(
                            &lines,
                            &own_rows(&lines, &leading, &name_token, flag),
                        )
                    })
                    .flatten()
            })
            .or_else(|| {
                one_space_sentence_value(&lines, &own_rows(&lines, &leading, &name_token, flag))
            });
        if !table_row && !uniformly_lowercase && spaced_value.is_none() {
            continue;
        }
        // 7. Whole token occurs glued and delimited in the raw text. Last
        //    since it's the only condition reading the document. Not asked
        //    of the spaced shape: its own name token is never glued to a
        //    value at all, that's the whole point of the discriminator.
        if spaced_value.is_none() && !glued_tokens.contains(&format!("-{short}{tail}")) {
            continue;
        }
        // Run up to the `=` becomes one single-dash long spelling; name
        // held bare, `Dashes::Single` adds the dash at display time.
        flag.spellings = vec![Spelling::single_dash(&name_token[1..])];
        match spaced_value {
            // The placeholder the row spaced after the name is the real
            // value; the grammar's swallowed guess never was one.
            Some((value, kind)) => {
                flag.value_name = Some(value);
                flag.value_kind = kind;
                flag.optional_join =
                    (kind == ValueKind::Optional).then_some(OptionalJoin::Separate);
            }
            None => match glued_value {
                // The document wrote the value spec, so it survives.
                Some(value) => flag.value_name = Some(value.to_string()),
                // Dropped by the grammar before this ran: the row's own
                // spaced ALL-CAPS value (`-fini SYMBOL`) if it has one,
                // else the correctly-named boolean.
                None => {
                    let caps = super::short_letter_word_family::spaced_caps_value(raw, &name_token);
                    flag.value_kind = caps.as_ref().map_or(ValueKind::None, |v| v.1);
                    flag.value_name = caps.map(|v| v.0);
                }
            },
        }
    }
}

/// A table-sourced single-dash-long flag S-145 declines (too few
/// unambiguous rows to qualify — every long alias here is comma-glued to
/// its short letter, `fuser`'s own `-a,--all`) is admitted on a third,
/// independent evidence source: the tool's own usage line, a document
/// location distinct from the table row itself, spells the exact
/// reconstructed name as one stand-alone bracketed token (`[-SIGNAL]`) —
/// direct proof, never a change to S-145. Never applied to a flag the
/// usage line itself produced (that would be self-attestation, no new
/// evidence at all — see `parse_bundled_shorts`'s own `-adhilswfr`).
/// Refused when the case changes at the split point (`memhog`'s
/// `[-rNUM]`): a glued value spec, never a longer name. Atlas S-172,
/// which carries the discriminator. Fixtures: `corpus/fuser/*`.
pub(super) fn repair_usage_attested_single_dash_long(flags: &mut [Entity], usage_lines: &[String]) {
    for flag in flags.iter_mut() {
        if !flag.provenance.sources.contains(&Source::HelpText)
            || flag.provenance.sources.contains(&Source::HelpTextSynopsis)
        {
            continue;
        }
        let Some(short) = flag.short() else { continue };
        if flag.long().is_some() || flag.value_kind != ValueKind::Required {
            continue;
        }
        let Some(tail) = flag.value_name.as_deref() else {
            continue;
        };
        if !is_option_name_tail(tail) || tail.chars().count() < MIN_SWALLOWED_NAME_CHARS {
            continue;
        }
        // A lowercase flag letter running straight into an uppercase
        // tail is a glued value spec, not a longer name (`memhog`'s
        // `-rNUM`); see this function's own doc comment.
        if short.is_ascii_lowercase() && tail.starts_with(|c: char| c.is_ascii_uppercase()) {
            continue;
        }
        let name = format!("{short}{tail}");
        let needle = format!("-{name}");
        let attested = usage_lines
            .iter()
            .any(|line| usage_line_has_standalone_token(line, &needle));
        if !attested {
            continue;
        }
        flag.spellings = vec![Spelling::single_dash(&name)];
        flag.value_name = None;
        flag.value_kind = ValueKind::None;
    }
}

/// A single-dash table row with no genuine placeholder (`memhog`'s `-f
/// mmap is backed by FILE`) reads its description's first word as a
/// fabricated value; the row's own text is never trusted to say what a
/// value is. The tool's own usage line is
/// ([`usage_derived_value_for_short`], same grammar and bundle logic
/// [`extract_usage_flags`] already uses) or it is left alone — `host`'s
/// own `-A`/`-s`/`-U`/`-4`/`-6`, named in no usage line at all, are
/// exactly this refusal. Scoped, like S-157, to a document with no
/// `--long` row ([`document_has_no_long_row`]); the floor is a flag
/// count ([`MIN_TABLE_ROWS`]). See docs/shapes.md S-176.
pub(super) fn recover_bare_word_first_description_word(
    flags: &mut [Entity],
    usage_lines: &[String],
    lines: &[&str],
) {
    if !document_has_no_long_row(lines) {
        return;
    }
    let short_only_help_text_flags = flags
        .iter()
        .filter(|f| {
            f.provenance.sources.contains(&Source::HelpText)
                && !f.provenance.sources.contains(&Source::HelpTextSynopsis)
                && f.short().is_some()
                && f.long().is_none()
        })
        .count();
    if short_only_help_text_flags < MIN_TABLE_ROWS {
        return;
    }
    for flag in flags.iter_mut() {
        if !flag.provenance.sources.contains(&Source::HelpText)
            || flag.provenance.sources.contains(&Source::HelpTextSynopsis)
        {
            continue;
        }
        if flag.description.is_some() || flag.long().is_some() {
            continue;
        }
        let Some(short) = flag.short() else { continue };
        // A letter the usage line never spells, in a usage line that
        // lists other flags, reads boolean when the row's remainder has
        // prose past the guessed value. See docs/shapes.md S-176 and
        // corpus/host/9.18.39-unlisted.
        let (usage_value, usage_kind, usage_join) =
            match usage_derived_value_for_short(usage_lines, short) {
                Some(found) => found,
                None if usage_names_flags(usage_lines)
                    && row_has_prose_past_value(lines, short, flag) =>
                {
                    (None, ValueKind::None, None)
                }
                None => continue,
            };
        let prefix = format!("-{short}");
        // Exactly one candidate row, never the first of several: `lsof`
        // documents `-T` twice, once in a packed multi-column summary
        // line and once in its own real row, and taking whichever comes
        // first read the summary's neighbouring flags into `-T`'s own
        // description. A row packing a second flag onto the same line
        // (a further `-word` token past the first) is refused the same
        // way, even when it is the only candidate.
        let mut candidates = lines.iter().filter(|l| l.trim_start().starts_with(&prefix));
        let Some(row) = candidates.next() else {
            continue;
        };
        if candidates.next().is_some() {
            continue;
        }
        let after_letter = &row.trim_start()[prefix.len()..];
        // A second flag token *packed onto the same line by a real column
        // gap* (`lsof`'s `-T disable TCP/TPI info  -U select Unix
        // socket`, two-plus spaces before `-U`) is refused — that row
        // documents more than one flag and taking the whole remainder
        // would read a neighbour's row into this one's description. A
        // single-spaced dash-word is ordinary prose mentioning another
        // flag (`kpartx`'s own `-l list partitions ... added by -a`) and
        // must not trip this guard.
        if let Some(gap) = find_multi_space_gap(after_letter) {
            if after_letter[gap..].trim_start().starts_with('-') {
                continue;
            }
        }
        // The row's own remainder is the description, whole, unless it
        // happens to open with the usage-named value as its own leading
        // token (`savelog`'s `-r rolldir - use rolldir...`: `rolldir` is
        // both the value and the row's own first word) — then only that
        // leading occurrence, and an immediately following ` - `
        // separator, are stripped off it
        // ([`strip_leading_value_spelling`]). `host`'s `-c specifies
        // query class for non-IN data` has no such overlap (`class`, the
        // real value, never opens the row), so the whole sentence stays
        // the description exactly as it reads.
        let trimmed = after_letter.trim_start();
        let desc_source = match usage_value.as_deref() {
            Some(v) if !v.is_empty() => strip_leading_value_spelling(trimmed, v).unwrap_or(trimmed),
            _ => trimmed,
        };
        let desc = desc_source.trim();
        if desc.is_empty() {
            continue;
        }
        flag.value_name = usage_value;
        flag.value_kind = usage_kind;
        flag.optional_join = usage_join;
        flag.description = non_empty_text(desc);
    }
}

/// True when the usage lines name at least one flag, so a letter they
/// omit is an omission rather than a tool whose synopsis lists none.
fn usage_names_flags(usage_lines: &[String]) -> bool {
    !extract_usage_flags(usage_lines).is_empty()
}

/// True when the one row starting `-<short>` carries at least two words
/// after the flag and the guessed value is its first word, so reading the
/// row as a boolean drops nothing.
fn row_has_prose_past_value(lines: &[&str], short: char, flag: &Entity) -> bool {
    let prefix = format!("-{short}");
    let Some(row) = lines.iter().find(|l| l.trim_start().starts_with(&prefix)) else {
        return false;
    };
    let mut words = row.trim_start()[prefix.len()..].split_whitespace();
    let first = words.next();
    first.is_some() && first == flag.value_name.as_deref() && words.next().is_some()
}

/// The row's own leading occurrence of the usage-named value, stripped
/// off the row's remainder along with an immediately following ` - `
/// separator, in whichever spelling the row itself uses for it: bare
/// (`savelog`'s `-r rolldir - use rolldir instead of .`), bracketed
/// (`lsof`'s `-F [f] select fields; -F? for help`, whose value is
/// already Optional and would otherwise be printed twice) or angled
/// (`<node>`). `None` when the row does not open with the value at all
/// (`host`'s `-c specifies query class for non-IN data`), and the whole
/// remainder is the description. The token must end at whitespace or at
/// the end of the row, so a longer word merely starting with the value's
/// own letters is never cut. See docs/shapes.md S-176.
fn strip_leading_value_spelling<'a>(trimmed: &'a str, value: &str) -> Option<&'a str> {
    for spelling in [
        value.to_string(),
        format!("[{value}]"),
        format!("<{value}>"),
    ] {
        let Some(rest) = trimmed.strip_prefix(spelling.as_str()) else {
            continue;
        };
        if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
            continue;
        }
        let rest = rest.trim_start();
        return Some(rest.strip_prefix("- ").unwrap_or(rest));
    }
    None
}

/// The value [`extract_usage_flags`] itself would assign `short`, read
/// straight off the usage line by the same grammar (a spaced placeholder,
/// `[-c class]`; a glued optional group, `[-s[<node>]]`; a glued
/// uppercase run, `[-fFILE]`) and the same bundle/alternation logic
/// ([`push_usage_token`]) every other usage-derived flag already goes
/// through — never a second, narrower reading of the usage line built
/// just for this repair. `Some((None, ValueKind::None))` when the usage
/// line spells the letter with no placeholder at all, alone, in an
/// alternation, or in a bundle (`kpartx`'s `[-a|-d|-u|-l]`, `host`'s
/// `[-aCdilrTvVw]`). `None` when the usage line never names this letter,
/// so the caller leaves the row untouched rather than assuming boolean.
/// See docs/shapes.md S-176.
fn usage_derived_value_for_short(
    usage_lines: &[String],
    short: char,
) -> Option<(Option<String>, ValueKind, Option<OptionalJoin>)> {
    extract_usage_flags(usage_lines)
        .into_iter()
        .find(|f| f.short() == Some(short) && f.long().is_none())
        .map(|f| (f.value_name, f.value_kind, f.optional_join))
}

/// A dash-prefixed usage-line word that normally reads as the generic
/// "any option" placeholder, or a swallowed-value split (`lshw`'s
/// `-format`), is the tool's own literal flag when the document also
/// carries a line reading exactly `<word> can be` — `lshw`'s own `format
/// can be`/`options can be` (atlas S-172). Repairs the matching broken
/// entry if one exists, else adds a plain, valueless spelling; the block
/// underneath stays its own flags either way, never folded into `choices`
/// here. See `docs/shapes.md` S-172.
pub(super) fn recover_can_be_placeholder_flags(
    usage_lines: &[String],
    lines: &[&str],
    flags: &mut Vec<Entity>,
) {
    for line in lines {
        let trimmed = line.trim();
        let Some(word) = trimmed.strip_suffix("can be").map(str::trim) else {
            continue;
        };
        if word.is_empty() || !word.chars().all(|c| c.is_ascii_alphanumeric()) {
            continue;
        }
        let name = word.to_ascii_lowercase();
        let dash_word = format!("-{name}");
        let attested = usage_lines
            .iter()
            .any(|u| usage_line_has_standalone_token(u, &dash_word));
        if !attested {
            continue;
        }
        if flags.iter().any(|f| {
            f.spellings
                .iter()
                .any(|s| s.dashes == Dashes::Single && s.name == name)
        }) {
            continue; // already a clean spelling; nothing to do
        }
        let broken = flags.iter_mut().find(|f| {
            f.long().is_none()
                && f.value_kind == ValueKind::Required
                && f.short()
                    .zip(f.value_name.as_deref())
                    .is_some_and(|(short, tail)| format!("{short}{tail}") == name)
        });
        match broken {
            Some(flag) => {
                flag.spellings = vec![Spelling::single_dash(&name)];
                flag.value_name = None;
                flag.value_kind = ValueKind::None;
            }
            None => {
                let mut flag = Entity::new(
                    EntityKind::Flag,
                    Provenance::single(Source::HelpTextSynopsis),
                );
                flag.spellings = vec![Spelling::single_dash(&name)];
                flags.push(flag);
            }
        }
    }
}

/// True when `needle` occurs in `line` bounded on both sides by a
/// bracket, whitespace, or the line's own edge — never glued to another
/// character, which would mean it is only part of a longer token. See
/// [`recover_can_be_placeholder_flags`].
fn usage_line_has_standalone_token(line: &str, needle: &str) -> bool {
    let is_boundary = |c: char| c.is_whitespace() || c == '[' || c == ']';
    let mut start = 0usize;
    while let Some(rel) = line[start..].find(needle) {
        let idx = start + rel;
        let before_ok = line[..idx].chars().next_back().is_none_or(is_boundary);
        let after_idx = idx + needle.len();
        let after_ok = line[after_idx..].chars().next().is_none_or(is_boundary);
        if before_ok && after_ok {
            return true;
        }
        start = idx + 1;
    }
    false
}

/// Fewest table-shaped single-dash rows a document must carry before
/// [`single_dash_long_table`] trusts it. Two, not one: a single such row
/// carries no evidence that the *document's own convention* is
/// multi-character single-dash names rather than a short flag followed
/// by a capitalized description word that happens to read the same way
/// (`-Xoption      Enable the option.`, indistinguishable from `-Xhelp`
/// by shape alone). A second row is what the whole table argument rests
/// on: mksquashfs's own `-Xhelp` sits beside `-Xcompression-level`,
/// `-Xstrategy` and others, none of them ambiguous. Same figure as
/// [`MIN_ATTESTED_SECTION_FLAGS`]'s own "more than a coincidence" floor.
const MIN_TABLE_ROWS: usize = 2;

/// True when a document's own option rows never introduce a `--` row
/// (checked against each physical line's own leading token, so a stray
/// `--` in prose is never mistaken for one — mksquashfs's own "Can be
/// used with dialog --gauge etc."), and at least [`MIN_TABLE_ROWS`] rows
/// are also [`row_is_table_shaped`] and carry an unambiguous, uniformly
/// lowercase multi-character name (`-comp`, `-mkfs-time`). Neither a
/// colon-glued convention (`sg_emc_trespass`'s own `-hr:`, no gap
/// anywhere) nor a bundled-short-flag document (`-2CDlNuVv`) nor a
/// single ambiguous row counting as its own evidence (`-Zscript`) ever
/// qualifies; only an already-unambiguous row may vouch for the
/// document. See [`is_table_leading_token`].
fn single_dash_long_table(lines: &[&str]) -> bool {
    if !document_has_no_long_row(lines) {
        return false;
    }
    let mut table_rows = 0usize;
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        let Some(rest) = trimmed.strip_prefix('-') else {
            continue;
        };
        if rest.starts_with('-') {
            continue;
        }
        if is_unambiguous_long_name(rest) && row_is_table_shaped(lines, idx) {
            table_rows += 1;
        }
    }
    table_rows >= MIN_TABLE_ROWS
}

/// True when a document's own option rows never introduce a `--` row
/// (checked against each physical line's own leading token, so a stray
/// `--` in prose — mksquashfs's own "Can be used with dialog --gauge
/// etc." — is never mistaken for one). The GCC/Clang glued-value
/// convention always documents `--help`/`--version` somewhere, so this
/// is the one discriminator every single-dash-only repair in this file
/// rests on, whatever further per-row evidence a given repair needs on
/// top of it. See [`single_dash_long_table`].
fn document_has_no_long_row(lines: &[&str]) -> bool {
    for line in lines {
        let trimmed = line.trim_start();
        let Some(rest) = trimmed.strip_prefix("--") else {
            continue;
        };
        if rest.starts_with(|c: char| c.is_alphanumeric())
            && !long_row_mirrors_single_dash(lines, rest)
        {
            return false;
        }
    }
    true
}

/// True when a `--name` row is only the mirror of a `-name` row of its
/// own (`ffplay`'s `-help topic` beside `--help topic`): the document
/// spells the same option both ways, so the `--` row is no evidence of
/// the GCC/Clang convention, which documents `--help` with no `-help`
/// row. See docs/shapes.md S-145.
fn long_row_mirrors_single_dash(lines: &[&str], rest: &str) -> bool {
    let name: String = rest.chars().take_while(|c| is_word_char(*c)).collect();
    lines.iter().any(|line| {
        line.trim_start()
            .strip_prefix('-')
            .and_then(|r| r.strip_prefix(name.as_str()))
            .is_some_and(|after| !after.starts_with(is_word_char))
    })
}

/// True when `rest` (a row's own text, dash already stripped) opens with
/// a name at least two characters long, every one of them a lowercase
/// letter, digit, hyphen or underscore — a spelling no reasonable
/// document would also use for the GCC/Clang glued-value convention or a
/// bundled-short-flag cluster, so it counts as real evidence of a
/// single-dash-long-naming document on its own. See
/// [`single_dash_long_table`].
fn is_unambiguous_long_name(rest: &str) -> bool {
    let name: String = rest.chars().take_while(|c| is_word_char(*c)).collect();
    name.chars().count() >= MIN_SWALLOWED_NAME_CHARS
        && name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// True when the row at `lines[idx]` shows a genuine table gap between
/// its own spelling and its description: a tab or a run of two or more
/// spaces somewhere past the name on the same line (`-pf <pseudo-file>`
/// tab-`add list...`), or nothing at all on this line because the real
/// description sits on a more-indented line directly beneath it
/// (`-Xhc`'s own next line, `Compress using LZ4 High Compression`). A
/// colon-glued row whose remaining text is single-spaced prose, with no
/// gap on this line and no deeper continuation, never qualifies. See
/// docs/shapes.md S-145.
fn row_is_table_shaped(lines: &[&str], idx: usize) -> bool {
    let line = lines[idx];
    let trimmed = line.trim_start();
    let Some(rest) = trimmed.strip_prefix('-') else {
        return false;
    };
    let name_len = rest.chars().take_while(|c| is_word_char(*c)).count();
    let after: String = rest.chars().skip(name_len).collect();
    if after.contains('\t') || after.contains("  ") {
        return true;
    }
    // A genuine placeholder (`<...>`/`[...]`) exactly one space after the
    // name is unambiguous evidence of a real value column even with no
    // visual gap at all: Xvfb's own headingless table (S-165) never pads
    // its columns, so `-render [default|mono|gray|color]` never earns the
    // tab/double-space evidence above on its own row. See docs/shapes.md
    // S-145.
    if let Some(stripped) = after.strip_prefix(' ') {
        if !stripped.starts_with(' ') && (stripped.starts_with('<') || stripped.starts_with('[')) {
            return true;
        }
    }
    let indent = leading_whitespace(line);
    lines
        .get(idx + 1)
        .is_some_and(|next| !next.trim().is_empty() && leading_whitespace(next) > indent)
}

/// True when some physical line's leading token (after trimming
/// indentation) is exactly `name_token`, word-bounded, on a row
/// [`row_is_table_shaped`] trusts — the row a single-dash-long table's
/// own rewrite is trusted to have read, rather than a fragment recovered
/// from elsewhere in the line.
fn is_table_leading_token(lines: &[&str], index: &LeadingTokenIndex, name_token: &str) -> bool {
    index
        .rows(name_token)
        .iter()
        .any(|&idx| row_is_table_shaped(lines, idx))
}

/// The leading `-word` token of an already-trimmed-or-not row.
fn leading_word_token(line: &str) -> &str {
    let trimmed = line.trim_start();
    let end = trimmed
        .char_indices()
        .skip(1)
        .find(|&(_, c)| !is_word_char(c))
        .map_or(trimmed.len(), |(i, _)| i);
    &trimmed[..end]
}

/// The rows leading with `name_token` that carry this flag's own
/// description (first three words), so a spelling repeated in several
/// tables (`-loop` in the player table and in AVOptions) reads each
/// flag's own row. Every row when the flag has no description or none
/// matches. See docs/shapes.md S-157.
fn own_rows(
    lines: &[&str],
    index: &LeadingTokenIndex,
    name_token: &str,
    flag: &Entity,
) -> Vec<usize> {
    let all = index.rows(name_token);
    let squash = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let head = flag.description.as_ref().map(|d| {
        let words: Vec<&str> = d.as_str().split_whitespace().take(3).collect();
        words.join(" ")
    });
    let Some(head) = head.filter(|h| !h.is_empty()) else {
        return all.to_vec();
    };
    let matched: Vec<usize> = all
        .iter()
        .copied()
        .filter(|&i| squash(lines[i]).contains(&head))
        .collect();
    if matched.is_empty() {
        all.to_vec()
    } else {
        matched
    }
}

/// Line numbers by leading `-word` token, built once per document so the
/// per-flag lookups below stay O(1) instead of rescanning every line.
struct LeadingTokenIndex<'a>(std::collections::HashMap<&'a str, Vec<usize>>);

impl<'a> LeadingTokenIndex<'a> {
    fn new(lines: &[&'a str]) -> Self {
        let mut map: std::collections::HashMap<&'a str, Vec<usize>> = Default::default();
        for (idx, line) in lines.iter().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with('-') {
                let end = trimmed
                    .char_indices()
                    .skip(1)
                    .find(|&(_, c)| !is_word_char(c))
                    .map_or(trimmed.len(), |(i, _)| i);
                map.entry(&trimmed[..end]).or_default().push(idx);
            }
        }
        Self(map)
    }

    fn rows(&self, token: &str) -> &[usize] {
        self.0.get(token).map_or(&[], Vec::as_slice)
    }
}

/// The value placeholder a row documents one space after `name_token`
/// (`-Xassembler <arg>`), never a description's own bracket or
/// capitalized word past a wider, tab-carrying gap (gcc's `-Wtraditional`
/// row, `-DMACRO`'s row). Angle- or bracket-delimited only — an
/// uppercase-led bare word is indistinguishable from a description's
/// first word, so it is out of scope here though the detector counts it.
/// See docs/shapes.md S-117 and
/// corpus/aarch64-linux-gnu-g++-13/13.3.0/help.txt.
pub(super) fn spaced_value_placeholder(raw: &str, name_token: &str) -> Option<(String, ValueKind)> {
    let hay: Vec<char> = raw.chars().collect();
    let needle: Vec<char> = name_token.chars().collect();
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    (0..=(hay.len() - needle.len())).find_map(|start| {
        let end = start + needle.len();
        if hay[start..end] != needle[..] {
            return None;
        }
        if start != 0 && is_word_char(hay[start - 1]) {
            return None;
        }
        if end < hay.len() && is_word_char(hay[end]) {
            return None;
        }
        // Exactly one space: a second space or a tab right after it is
        // already the description column's own gap, never this row's
        // value separator.
        if hay.get(end) != Some(&' ') || matches!(hay.get(end + 1), Some(' ' | '\t')) {
            return None;
        }
        placeholder_at(&hay, end + 1)
    })
}

/// The placeholder token starting at `hay[start]`, if any — the shape half
/// of [`spaced_value_placeholder`], split out so each bracket kind's span
/// search stays a one-liner.
fn placeholder_at(hay: &[char], start: usize) -> Option<(String, ValueKind)> {
    let first = *hay.get(start)?;
    let close_of = |from: usize, close: char| (from..hay.len()).find(|&i| hay[i] == close);
    let mut end = match first {
        '<' => close_of(start, '>')?,
        '[' => close_of(start, ']')?,
        _ => return None,
    };
    let mut kind = if first == '<' {
        ValueKind::Required
    } else {
        ValueKind::Optional
    };
    // Further groups glued on with no whitespace belong to the same
    // placeholder: `[+|-]<name>`, `<name>=<value>`. A glued angle group
    // makes the value required. See docs/shapes.md S-200.
    loop {
        let next = if hay.get(end + 1) == Some(&'=') {
            end + 2
        } else {
            end + 1
        };
        let (close, is_angle) = match hay.get(next) {
            Some('<') => ('>', true),
            Some('[') => (']', false),
            _ => break,
        };
        let Some(c) = close_of(next, close) else {
            break;
        };
        if hay[next..c].iter().any(|ch| ch.is_whitespace()) {
            break;
        }
        end = c;
        if is_angle {
            kind = ValueKind::Required;
        }
    }
    Some((hay[start..=end].iter().collect(), kind))
}

/// The bare-word value name a single-dash-long-table row (S-145) documents
/// one space after `name_token`, no bracket or angle placeholder —
/// `-audit int`. Only inside a table (S-145's own gate), since outside one
/// a bare word is a description's first word (gcc's `-DMACRO` row).
/// Scoped to `name_token`'s own row (never a later mention in another
/// row's description — `dbiprof`'s `-match` inside `-case_sensitive`'s own
/// text). Stops at the first whitespace, so a ragged three-column table
/// (`qemu-arm64-static`) can't donate its next column, and a comma run
/// (`strategy1,...,strategyN`) survives whole since it has no space in it.
/// See docs/shapes.md S-157.
fn spaced_bare_word_value(lines: &[&str], rows: &[usize]) -> Option<(String, ValueKind)> {
    let name_token = rows.first().map(|&i| leading_word_token(lines[i]))?;
    rows.iter().find_map(|&idx| {
        let line = lines[idx];
        let trimmed = line.trim_start();
        let after = trimmed.strip_prefix(name_token)?;
        if after.starts_with(is_word_char) {
            return None;
        }
        let after = after.strip_prefix(' ')?;
        if after.starts_with([' ', '\t', '<', '[']) {
            return None;
        }
        let value = gap_cut_two_word_value(after)
            .unwrap_or_else(|| after.split_whitespace().next().unwrap_or(""));
        if value.is_empty() {
            return None;
        }
        // A row separates its value from its description by a real column
        // gap; prose that merely names a spelling does not. mksquashfs's
        // `-one-file-system-x` describes itself as "-one-file-system
        // option except ...", which donated the fabricated value `option`
        // to `-one-file-system` itself before this check existed.
        let rest = &after[value.len()..];
        if !rest.is_empty() && !rest.starts_with(['\t']) && !rest.starts_with("  ") {
            return None;
        }
        value
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
            .then(|| (value.to_string(), ValueKind::Required))
    })
}

/// A lowercase value and then a capitalised sentence one space on
/// (`-Logfile file Set logfile name.`), in or outside a table. See
/// docs/shapes.md S-262 and corpus/screen/4.09.01.
fn one_space_sentence_value(lines: &[&str], rows: &[usize]) -> Option<(String, ValueKind)> {
    let name_token = rows.first().map(|&i| leading_word_token(lines[i]))?;
    let lower = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase());
    rows.iter().find_map(|&idx| {
        let after = lines[idx].trim_start().strip_prefix(name_token)?;
        let mut words = after.strip_prefix(' ')?.split(' ');
        let (value, first, second) = (words.next()?, words.next()?, words.next()?);
        (lower(value) && starts_a_sentence(first) && lower(second.trim_end_matches('.')))
            .then(|| (value.to_string(), ValueKind::Required))
    })
}

/// A two-word lowercase placeholder (`window title`, `loop count`,
/// `x pos`) that a real column gap (tab or two spaces) closes. An
/// uppercase second word is the next column (`range[,...] QEMU_DFILTER`),
/// never part of the value. See docs/shapes.md S-157.
fn gap_cut_two_word_value(after: &str) -> Option<&str> {
    let end = after
        .find(['\t'])
        .into_iter()
        .chain(after.find("  "))
        .min()?;
    let seg = &after[..end];
    let mut words = seg.split(' ');
    let (first, second) = (words.next()?, words.next()?);
    let plain = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase());
    (words.next().is_none() && plain(first) && plain(second)).then_some(seg)
}

/// Split a swallowed tail into the option-name half and the glued value
/// half: `"umber=N"` → `("umber", Some("N"))`, `"elp"` → `("elp", None)`.
/// `None` when the tail ends at the `=` with nothing after it (`"oo="`)
/// — no evidence for either reading. Splits at the *first* `=`, which is
/// what makes `dbiprof`'s `-match=K=V` come out right. Twin of
/// `xtask::single_dash_long::split_glued_value`.
pub(super) fn split_glued_value(tail: &str) -> Option<(&str, Option<&str>)> {
    match tail.split_once('=') {
        Some((_, "")) => None,
        Some((name, value)) => Some((name, Some(value))),
        None => Some((tail, None)),
    }
}

/// True when `tail` could be the rest of a single-dash long option's
/// name: ASCII alphanumerics, `-` and `_`, with at least one letter.
/// The letter requirement stops a glued numeric argument (`-b4096`)
/// from riding in on a technically-alphanumeric run. `_` is admitted on
/// the same footing as `-` (a word separator, not value-spec
/// punctuation). Twin of `xtask::single_dash_long::is_option_name_tail`.
/// See docs/shapes.md S-035.
pub(super) fn is_option_name_tail(tail: &str) -> bool {
    tail.chars().any(|c| c.is_ascii_alphabetic())
        && tail
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// True when `token` carries no ASCII uppercase letter at all — the
/// discriminator against the GCC/Clang glued-value convention
/// (`-DMACRO`, `-oOUTFILE`). Measured over the whole token, not just
/// the tail, since `-oOUTFILE`'s flag letter is lowercase.
pub(super) fn token_is_uniformly_lowercase(token: &str) -> bool {
    !token.chars().any(|c| c.is_ascii_uppercase())
}

/// Restore a value the single-dash long-option repair cleared, anchored
/// against a run-mate's already-correct value and the raw document's
/// own literal phrase — never invented, never merging spellings.
/// `ffplay --help` documents `-h`/`-?`/`-help`/`--help topic` as four
/// rows; [`repair_single_dash_long_options`] rewrites `-help` correctly
/// but clears its value (already dropped by the grammar by the time it
/// runs, a deliberate limitation left untouched). This function
/// restores `-help`'s value from its run-mates' evidence only. See
/// docs/shapes.md S-007.
///
/// Corrected only when: option-table-sourced, single spelling; an
/// adjacent run sharing description and `group` contains another entity
/// already carrying a real value (the anchor); and the raw document
/// literally contains `<this row's spelling> <that value>` as a
/// delimited phrase.
///
/// Deliberately does not merge run-mates into one multi-spelling
/// entity, even when their values match — an earlier version did, and
/// a fleet sweep found six real, unrelated pairs sharing boilerplate
/// commentary (`as`'s `-w`/`-X`, both "ignored"; `lto-dump`'s
/// `-C`/`-CC`, both "[disabled]") that description equality alone
/// cannot tell from a genuine alias. A repeat-count guard doesn't
/// discriminate either: the false positives recur exactly as often as
/// genuine aliases like `gold`'s `-R`/`-rpath`.
pub(super) fn recover_anchored_values(mut flags: Vec<Entity>, raw: &str) -> Vec<Entity> {
    fn eligible(f: &Entity) -> bool {
        f.spellings.len() == 1
            && f.range().is_none()
            && f.description.is_some()
            && f.provenance.sources.contains(&Source::HelpText)
            && !f.provenance.sources.contains(&Source::HelpTextSynopsis)
    }

    // Chain adjacent, eligible rows that share a description and a table
    // (`group`) into runs — the same evidence boundary a genuine alias run
    // must respect, so a table boundary (ffplay's own `AVCodecContext
    // AVOptions:` block starting right after `Main options:` ends) can
    // never be crossed even if two unrelated rows happen to repeat the
    // same description.
    let mut run_start = 0;
    while run_start < flags.len() {
        let mut run_end = run_start + 1;
        while run_end < flags.len()
            && eligible(&flags[run_end])
            && eligible(&flags[run_end - 1])
            && flags[run_end].description == flags[run_start].description
            && flags[run_end].group == flags[run_start].group
        {
            run_end += 1;
        }
        if run_end - run_start >= 2 {
            recover_run(&mut flags[run_start..run_end], raw);
        }
        run_start = run_end;
    }
    flags
}

/// A `+word` row (`parse_plus_sigil_spec`) reads a bare, unbracketed value
/// correctly; its `-word` sibling goes through
/// [`repair_single_dash_long_options`] instead, which only recovers a
/// bracket/angle or `=`-glued value and drops a bare one. Borrows the
/// already-correct value from the `+word` side rather than teaching the
/// ordinary repair to guess at bare words. Never overwrites a `-word` row
/// that already carries its own value. See docs/shapes.md S-163.
pub(super) fn borrow_plus_word_value_for_dash_sibling(mut flags: Vec<Entity>) -> Vec<Entity> {
    let borrowed: Vec<(String, String, ValueKind, Option<OptionalJoin>)> = flags
        .iter()
        .filter_map(|f| {
            if f.spellings.len() != 1 || f.spellings[0].dashes != Dashes::None {
                return None;
            }
            let name = &f.spellings[0].name;
            let base = name.strip_prefix('+')?;
            if base.is_empty() {
                return None;
            }
            let value = f.value_name.as_ref()?;
            Some((
                base.to_string(),
                value.clone(),
                f.value_kind,
                f.optional_join,
            ))
        })
        .collect();
    for (base, value, kind, join) in borrowed {
        if let Some(sibling) = flags.iter_mut().find(|f| {
            f.spellings.len() == 1
                && f.spellings[0].dashes == Dashes::Single
                && f.spellings[0].name == base
                && f.value_name.is_none()
        }) {
            sibling.value_name = Some(value);
            sibling.value_kind = kind;
            sibling.optional_join = join;
        }
    }
    flags
}

/// When a `+/-name` alternation row (S-163) expands to a `-word` spelling
/// an *ordinary* row elsewhere already documents (Xvfb's own `-render`),
/// the expansion contributes only the spelling the existing row lacks,
/// never overwriting its value, choices or description. Run last, after
/// every other repair. Scoped to exactly the words the document's own
/// alternation rows name, never a general duplicate-spelling merge: `du`'s
/// `--time`/`--time=WORD` legitimately share one spelling for two forms
/// elsewhere in the fleet. See docs/shapes.md S-163.
pub(super) fn resolve_alternation_spelling_collisions(
    mut flags: Vec<Entity>,
    raw: &str,
) -> Vec<Entity> {
    let alt_words: std::collections::HashSet<String> = raw
        .lines()
        .filter_map(|line| {
            let token = line.split_whitespace().next()?;
            plus_minus_alternation_word(token).map(str::to_string)
        })
        .collect();
    if alt_words.is_empty() {
        return flags;
    }
    for word in alt_words {
        let dupes: Vec<usize> = flags
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                f.spellings.len() == 1
                    && f.spellings[0].dashes == Dashes::Single
                    && f.spellings[0].name == word
            })
            .map(|(i, _)| i)
            .collect();
        if dupes.len() < 2 {
            continue;
        }
        // Prefer the row that already carries a real value or choices —
        // the pre-existing ordinary row's own value spec — over the
        // alternation expansion's shared, valueless half. A tie (neither
        // carries one) keeps the earliest, document-order entry.
        let keep = dupes
            .iter()
            .copied()
            .find(|&i| flags[i].value_name.is_some() || !flags[i].choices.is_empty())
            .unwrap_or(dupes[0]);
        let mut drop: Vec<usize> = dupes.into_iter().filter(|&i| i != keep).collect();
        drop.sort_unstable_by(|a, b| b.cmp(a));
        for i in drop {
            flags.remove(i);
        }
    }
    flags
}

/// One [`recover_anchored_values`] run: same description, same table, each
/// row one spelling. Finds the value this run's own well-parsed rows
/// already agree the shared description takes (if any), then restores it
/// — in place, never reordering or merging — onto any run-mate whose own
/// row literally documents that exact value glued to its own spelling.
fn recover_run(run: &mut [Entity], raw: &str) {
    let anchor = run
        .iter()
        .find(|f| f.value_kind != ValueKind::None && f.value_name.is_some())
        .map(|f| {
            (
                f.value_name.clone().expect("checked Some above"),
                f.value_kind,
                f.optional_join,
            )
        });
    let Some((value, kind, join)) = anchor else {
        return;
    };
    for f in run.iter_mut() {
        if f.value_kind == ValueKind::None
            && f.value_name.is_none()
            && f.single_dash()
            && f.spellings.len() == 1
        {
            let phrase = format!("{} {value}", f.spellings[0].typed());
            if token_occurs_glued(raw, &phrase) {
                f.value_name = Some(value.clone());
                f.value_kind = kind;
                f.optional_join = join;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- the repeated-character flag repair -----------------------------

    /// `bpftrace`'s real troubleshooting block, byte-exact. See
    /// docs/shapes.md S-035 and
    /// corpus/killsnoop.bt/audit-seed2/help.stderr.txt.
    const BPFTRACE_TROUBLESHOOTING: &str = concat!(
        "TROUBLESHOOTING OPTIONS:\n",
        "    -v                      verbose messages\n",
        "    -vv                     more verbose messages (max 2)\n",
        "    -d                      (dry run) debug info\n",
        "    -dd                     (dry run) verbose debug info\n",
    );

    #[test]
    fn bpftraces_repeated_character_flags_become_single_dash_long_options() {
        let parsed = parse(BPFTRACE_TROUBLESHOOTING);
        for (name, description) in [
            ("vv", "more verbose messages (max 2)"),
            ("dd", "(dry run) verbose debug info"),
        ] {
            let flag = flag_named(&parsed, name);
            assert!(flag.single_dash(), "-{name} is spelled with one dash");
            assert_eq!(flag.spelling(), format!("-{name}"));
            assert_eq!(flag.short(), None);
            assert_eq!(flag.value_name, None);
            assert_eq!(flag.value_kind, ValueKind::None);
            assert_eq!(
                flag.description.as_ref().map(|t| t.as_str()),
                Some(description),
                "the row's own description must survive the repair"
            );
        }
        // The booleans the repair reads as evidence stay untouched.
        for short in ['v', 'd'] {
            let flag = parsed
                .flags
                .iter()
                .find(|f| f.short() == Some(short))
                .unwrap_or_else(|| panic!("-{short} must survive"));
            assert_eq!(flag.value_kind, ValueKind::None);
        }
    }

    /// `lessecho`'s `[-nn]` is character-for-character this shape but a
    /// correct parse of a real number-taking flag; survives only
    /// because `lessecho` never writes a bare `-n`. See docs/shapes.md
    /// S-035.
    #[test]
    fn lessechos_real_glued_character_arguments_are_left_alone() {
        let raw = "usage: lessecho [-ox] [-cx] [-pn] [-dn] [-mx] [-nn] [-ex] [-a] file ...\n";
        let parsed = parse(raw);
        assert!(
            parsed.flags.iter().all(|f| f.long().is_none()),
            "no lessecho flag may be rewritten: {:?}",
            parsed
                .flags
                .iter()
                .map(|f| f.spelling())
                .collect::<Vec<_>>()
        );
        // The identical token is repaired once the bare spelling is
        // declared a boolean, confirming that condition does the work.
        let parsed = parse("  -n         never overwrite\n  -nn        never ever overwrite\n");
        assert!(flag_named(&parsed, "nn").single_dash());
    }

    /// `memhog`'s own text: its usage line brackets `[-rNUM]` exactly
    /// the way `fuser`'s brackets `[-SIGNAL]`, but `-r` valued `NUM` is
    /// the correct parse and the usage-attested repair must leave it
    /// alone. The case change at the split point is the whole
    /// discriminator. See docs/shapes.md S-172.
    ///
    /// One deviation from the raw bytes, deliberate: memhog's first line
    /// opens on its own program name with no `usage:` label, which the
    /// real pipeline recognizes because it knows the program it ran and
    /// this bare [`parse`] does not. The label is added so the standalone
    /// parse reaches the same rule; every other byte is memhog's own.
    #[test]
    fn memhogs_glued_uppercase_placeholder_is_never_usage_attested() {
        let raw = concat!(
            "usage: memhog [-fFILE] [-rNUM] [-H] size[kmg] [policy [nodeset]]\n",
            "-f mmap is backed by FILE\n",
            "-rNUM repeat memset NUM times\n",
            "-H disable transparent hugepages\n",
        );
        let parsed = parse(raw);
        let r = parsed
            .flags
            .iter()
            .find(|f| f.short() == Some('r'))
            .expect("-r must survive as its own short flag");
        assert_eq!(r.value_name.as_deref(), Some("NUM"));
        assert_eq!(r.value_kind, ValueKind::Required);
        assert!(
            !parsed.flags.iter().any(|f| f.spelling() == "-rNUM"),
            "-rNUM is a glued value spec, never a spelling: {:?}",
            parsed
                .flags
                .iter()
                .map(|f| f.spelling())
                .collect::<Vec<_>>()
        );
    }

    /// `savelog --help`'s own bytes, byte-exact (minus the trailing rows
    /// this test doesn't need): `-r rolldir`'s usage placeholder is
    /// `rolldir` itself, a spaced usage-line value
    /// ([`usage_derived_value_for_short`]'s own case), and `rolldir` also
    /// happens to be the row's own leading word (`-r rolldir - use
    /// rolldir...`) — the row's gap before its own ` - ` separator
    /// collapsed to one space because `rolldir` is long, which used to
    /// read it as a fabricated placeholder guess and throw the real
    /// value away recovering the description. Both survive: value from
    /// the usage line, description from the row's own remainder past
    /// that leading occurrence. See docs/shapes.md S-176 and
    /// audit/queue-captures/savelog/0.stdout.
    #[test]
    fn savelogs_own_dash_separator_keeps_a_narrow_gapped_value_and_recovers_its_description() {
        let raw = concat!(
            "Usage: savelog [-m mode] [-u user] [-g group] [-t] [-c cycle] [-p]\n",
            "             [-j] [-C] [-d] [-l] [-r rolldir] [-n] [-q] file ...\n",
            "\t-m mode\t   - chmod log files to mode\n",
            "\t-u user\t   - chown log files to user\n",
            "\t-g group   - chgrp log files to group\n",
            "\t-c cycle   - save cycle versions of the logfile (default: 7)\n",
            "\t-r rolldir - use rolldir instead of . to roll files\n",
        );
        let parsed = parse(raw);
        let r = parsed
            .flags
            .iter()
            .find(|f| f.short() == Some('r'))
            .expect("-r must survive as its own short flag");
        assert_eq!(
            r.value_name.as_deref(),
            Some("rolldir"),
            "the genuine value must never be thrown away"
        );
        assert_eq!(r.value_kind, ValueKind::Required);
        assert_eq!(
            r.description.as_ref().map(Text::as_str),
            Some("use rolldir instead of . to roll files")
        );
    }

    /// `host --help`'s own bytes, byte-exact: a single-dash table with no
    /// column gap at all, where every row used to read its description's
    /// first word as a fabricated value. `-c`/`-N`/`-t`/`-W` each get
    /// their real value (`class`/`ndots`/`type`/`time`) from `host`'s own
    /// usage line's spaced placeholder; `-a` is a member of the usage
    /// line's own bundle `[-aCdilrTvVw]` and is read boolean, its real
    /// description recovered with no value fabricated. `-A`, named in no
    /// usage line at all, is the deliberate residual this rule leaves
    /// alone rather than guess at. See docs/shapes.md S-176 and
    /// corpus/host/9.18.39.
    #[test]
    fn hosts_own_usage_line_supplies_every_valued_flags_real_name() {
        let raw = concat!(
            "Usage: host [-aCdilrTvVw] [-c class] [-N ndots] [-t type] [-W time]\n",
            "            [-R number] [-m flag] [-p port] hostname [server]\n",
            "       -a is equivalent to -v -t ANY\n",
            "       -A is like -a but omits RRSIG, NSEC, NSEC3\n",
            "       -c specifies query class for non-IN data\n",
            "       -N changes the number of dots allowed before root lookup is done\n",
            "       -t specifies the query type\n",
            "       -W specifies how long to wait for a reply\n",
        );
        let parsed = parse_named(raw, "host");
        let short = |c: char| {
            parsed
                .flags
                .iter()
                .find(|f| f.short() == Some(c))
                .unwrap_or_else(|| panic!("no -{c} in {:?}", parsed.flags))
        };
        for (letter, value) in [('c', "class"), ('N', "ndots"), ('t', "type"), ('W', "time")] {
            let f = short(letter);
            assert_eq!(
                f.value_name.as_deref(),
                Some(value),
                "-{letter} must keep the usage line's own value name"
            );
            assert_eq!(f.value_kind, ValueKind::Required);
            assert!(
                f.description.is_some(),
                "-{letter} must recover its real description too"
            );
        }
        let a = short('a');
        assert_eq!(a.value_name, None, "-a is boolean per the usage bundle");
        assert_eq!(a.value_kind, ValueKind::None);
        assert_eq!(
            a.description.as_ref().map(Text::as_str),
            Some("is equivalent to -v -t ANY")
        );
        // `-A` is named in no usage line: boolean, whole row kept.
        let big_a = short('A');
        assert_eq!(big_a.value_name, None);
        assert_eq!(
            big_a.description.as_ref().map(Text::as_str),
            Some("is like -a but omits RRSIG, NSEC, NSEC3")
        );
    }

    /// `kpartx --help`'s own bytes, byte-exact: every flag is boolean.
    /// `-f`/`-g`/`-p`/`-r`/`-v`, each its own bracketed usage token
    /// (`[-r]`), already lost their fabricated values to the row-only
    /// repair; `-a`/`-d`/`-u`/`-l`, members of the usage line's own
    /// alternation `[-a|-d|-u|-l]`, did not — the alternation shape is
    /// this rule's own addition. `-l`'s own row, "list partitions ...
    /// added by -a", is prose merely mentioning another flag and must
    /// not trip the packed-multi-column-row guard the way a real
    /// two-plus-space gap would. See docs/shapes.md S-176 and
    /// corpus/kpartx (unfixtured; captured live, `kpartx` prints its own
    /// usage with no arguments).
    #[test]
    fn kpartxs_alternation_members_are_read_boolean_not_valued() {
        let raw = concat!(
            "Usage:\n",
            "  kpartx [-a|-d|-u|-l] [-r] [-p] [-f] [-g] [-s|-n] [-v] wholedisk\n",
            "\t-a add partition devmappings\n",
            "\t-r devmappings will be readonly\n",
            "\t-d del partition devmappings\n",
            "\t-u update partition devmappings\n",
            "\t-l list partitions devmappings that would be added by -a\n",
            "\t-v verbose\n",
        );
        let parsed = parse_named(raw, "kpartx");
        for letter in ['a', 'd', 'u', 'l', 'r', 'v'] {
            let f = parsed
                .flags
                .iter()
                .find(|f| f.short() == Some(letter))
                .unwrap_or_else(|| panic!("no -{letter} in {:?}", parsed.flags));
            assert_eq!(f.value_name, None, "-{letter} must be read boolean");
            assert_eq!(f.value_kind, ValueKind::None);
            assert!(
                f.description.is_some(),
                "-{letter} must still recover its real description"
            );
        }
    }

    /// `lsof -h`'s own bytes, byte-exact (the rows this test needs):
    /// `-F`'s usage placeholder is the optional `[f]`, and the row's own
    /// remainder opens with that same `[f]` — the description must be
    /// the sentence alone, never the placeholder printed a second time
    /// beside the value the flag already carries. The packed
    /// multi-column `-T`/`-U`/`-v` summary line is here too: `-T` has
    /// two candidate rows and must keep the real value `fqs` from its
    /// own row, untouched by this repair. See docs/shapes.md S-176 and
    /// corpus/lsof/4.95.0.
    #[test]
    fn lsofs_bracketed_optional_value_is_not_printed_twice_in_its_description() {
        let raw = concat!(
            "lsof 4.95.0\n",
            " usage: [-?abhKlnNoOPRtUvVX] [+|-c c] [+|-d s] [+D D] [+|-E] [+|-e s] [+|-f[gG]]\n",
            " [-F [f]] [-g [s]] [-i [i]] [+|-L [l]] [+m [m]] [+|-M] [-o [o]] [-p s]\n",
            " [+|-r [t]] [-s [p:s]] [-S [t]] [-T [t]] [-u s] [+|-w] [-x [fl]] [--] [names]\n",
            "  -T disable TCP/TPI info  -U select Unix socket      -v list version info\n",
            "  -F [f] select fields; -F? for help  \n",
            "  -T fqs TCP/TPI Fl,Q,St (s) info\n",
            "  -g [s] exclude(^)|select and print process group IDs\n",
        );
        let parsed = parse_named(raw, "lsof");
        let f = parsed
            .flags
            .iter()
            .find(|f| f.short() == Some('F'))
            .unwrap_or_else(|| panic!("no -F in {:?}", parsed.flags));
        assert_eq!(f.value_name.as_deref(), Some("f"));
        assert_eq!(f.value_kind, ValueKind::Optional);
        assert_eq!(
            f.description.as_ref().map(Text::as_str),
            Some("select fields; -F? for help"),
            "-F's own bracketed placeholder must not open its description"
        );
    }

    /// `numastat --help`'s own bytes, byte-exact: `-s[<node>]` is a
    /// glued optional group on the usage line, the third of the rule's
    /// four usage spellings (a bare uppercase run, a spaced placeholder,
    /// a glued optional group, no placeholder at all). `-p <PID>|<pattern>`
    /// is a spaced placeholder carrying its own alternation. See
    /// docs/shapes.md S-176.
    #[test]
    fn numastats_glued_optional_group_keeps_its_own_bracket_value() {
        let raw = concat!(
            "Usage: numastat [-c] [-p <PID>|<pattern>] [-s[<node>]] [-v]\n",
            "-c to minimize column widths\n",
            "-p <PID>|<pattern> to show process info\n",
            "-s[<node>] to sort data by total column or <node>\n",
            "-v to make some reports more verbose\n",
        );
        let parsed = parse_named(raw, "numastat");
        let s = parsed
            .flags
            .iter()
            .find(|f| f.short() == Some('s'))
            .expect("no -s in numastat's flags");
        assert_eq!(s.value_kind, ValueKind::Optional);
        assert!(s.value_name.as_deref().is_some_and(|v| v.contains("node")));
        assert!(s.description.is_some());
        let p = parsed
            .flags
            .iter()
            .find(|f| f.short() == Some('p'))
            .expect("no -p in numastat's flags");
        assert_eq!(p.value_kind, ValueKind::Required);
        assert!(p.description.is_some());
    }

    /// A spaced value is indistinguishable from a glued one once stored;
    /// the raw text is what decides.
    #[test]
    fn a_spaced_value_is_never_repaired() {
        let parsed = parse("  -v         verbose\n  -v v       take a v\n");
        assert!(
            parsed.flags.iter().all(|f| f.long().is_none()),
            "only a glued token may be repaired: {:?}",
            parsed
                .flags
                .iter()
                .map(|f| f.spelling())
                .collect::<Vec<_>>()
        );
    }

    /// The bundle and long-option families sharing the same fingerprint
    /// must come through untouched.
    #[test]
    fn the_bundle_and_long_option_families_are_not_repaired_as_repeats() {
        let parsed = parse("  -2         two\n  -2CDlNuVv  a cluster\n");
        assert!(
            parsed.flags.iter().all(|f| f.long().is_none()),
            "{:?}",
            parsed
                .flags
                .iter()
                .map(|f| f.spelling())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn value_repeats_short_is_case_sensitive_and_rejects_empty() {
        assert!(value_repeats_short('v', "v"));
        assert!(value_repeats_short('v', "vv"));
        assert!(!value_repeats_short('v', "V"));
        assert!(!value_repeats_short('W', "all"));
        assert!(!value_repeats_short('v', ""));
    }

    #[test]
    fn token_occurs_glued_needs_both_boundaries() {
        assert!(token_occurs_glued("    -vv    more verbose\n", "-vv"));
        assert!(!token_occurs_glued("    -vvv   even more\n", "-vv"));
        assert!(!token_occurs_glued("    -v v   spaced\n", "-vv"));
        assert!(!token_occurs_glued("", "-vv"));
    }

    /// The index is an optimization only, so what's worth pinning is
    /// agreement: [`GluedTokenIndex::contains`] and [`token_occurs_glued`]
    /// must return the same answer for every case where they could
    /// plausibly disagree — glued neighbours, document-boundary tokens,
    /// a real but non-delimited substring, a repeated token, a
    /// non-word-character candidate, and multi-byte delimiters (where a
    /// byte-offset index would panic or miss).
    #[test]
    fn indexed_form_agrees_with_scanning_form() {
        let cases: &[(&str, &str, bool)] = &[
            // glued vs delimited
            ("    -vv    more verbose\n", "-vv", true),
            ("    -vvv   even more\n", "-vv", false),
            ("    -v v   spaced\n", "-vv", false),
            ("  -help_me  ", "-help", false),
            // flush against the start and the end of the document
            ("-help", "-help", true),
            ("-help  print this\n", "-help", true),
            ("see -help", "-help", true),
            ("see -helper", "-help", false),
            // a substring, but not a delimited one
            ("  --help  ", "-help", false),
            ("  x-help  ", "-help", false),
            // the same token more than once
            ("-cpu model\n-cpu model\n", "-cpu", true),
            // a candidate carrying a non-word character
            (
                "  -foffload=<targets>   offload\n",
                "-foffload=<targets>",
                true,
            ),
            ("  -foffload=<targets>x  ", "-foffload=<targets>", false),
            ("  -foffload  ", "-foffload=<targets>", false),
            // leading run repeated, remainder behind only one of them
            ("-a=c and -a=b\n", "-a=b", true),
            ("-a=c and -a=cc\n", "-a=b", false),
            ("-a=bc\n", "-a=b", false),
            // the fallback: a candidate that opens on a non-word character
            ("a=b", "=b", false),
            (" =b ", "=b", true),
            // degenerate
            ("", "-vv", false),
            ("-vv", "", false),
            // multi-byte delimiters on both sides
            ("★-help★", "-help", true),
            ("… -cpu …", "-cpu", true),
        ];
        for &(raw, candidate, expected) in cases {
            let scanned = token_occurs_glued(raw, candidate);
            let indexed = GluedTokenIndex::new(raw).contains(candidate);
            assert_eq!(
                scanned, expected,
                "scanning form disagreed with the documented answer for {candidate:?} in {raw:?}"
            );
            assert_eq!(
                indexed, scanned,
                "indexed form disagreed with the scanning form for {candidate:?} in {raw:?}"
            );
        }
    }

    // --- the single-dash long-option repair -----------------------------

    /// `qemu-arm64-static`'s real option table, byte-exact. See
    /// docs/shapes.md S-035 and corpus/qemu-arm64-static/audit-seed2/help.txt.
    const QEMU_TABLE: &str = concat!(
        "-h                                        print this help\n",
        "-help                                     \n",
        "-g port              QEMU_GDB             wait gdb connection to 'port'\n",
        "-cpu model           QEMU_CPU             select CPU (-cpu help for list)\n",
        "-one-insn-per-tb     QEMU_ONE_INSN_PER_TB run with one guest instruction per emulated TB\n",
        "-version             QEMU_VERSION         display version information and exit\n",
    );

    #[test]
    fn qemus_single_dash_long_options_keep_their_real_names() {
        let parsed = parse(QEMU_TABLE);
        for name in ["help", "one-insn-per-tb", "version"] {
            let flag = flag_named(&parsed, name);
            assert!(flag.single_dash(), "-{name} is spelled with one dash");
            assert_eq!(flag.spelling(), format!("-{name}"));
            assert_eq!(flag.short(), None);
            assert_eq!(flag.value_name, None);
            assert_eq!(flag.value_kind, ValueKind::None);
        }
    }

    /// `-cpu`'s own bare-word value name (S-157): the row's second column
    /// (`model`) is a real value, one whitespace-delimited token past the
    /// name, never swallowed into the third (`QEMU_CPU`) column.
    #[test]
    fn qemus_bare_word_table_value_is_recovered() {
        let parsed = parse(QEMU_TABLE);
        let cpu = flag_named(&parsed, "cpu");
        assert!(cpu.single_dash());
        assert_eq!(cpu.short(), None);
        assert_eq!(cpu.value_name.as_deref(), Some("model"));
        assert_eq!(cpu.value_kind, ValueKind::Required);
    }

    /// `-g port` stores a `value_name` exactly as `-help` stores
    /// `"elp"`; only the space in the raw text tells them apart.
    #[test]
    fn qemus_genuine_valued_short_flags_on_adjacent_rows_are_left_alone() {
        let parsed = parse(QEMU_TABLE);
        let g = parsed
            .flags
            .iter()
            .find(|f| f.short() == Some('g'))
            .expect("-g must survive as a short flag");
        assert_eq!(
            g.long(),
            None,
            "-g port is a correct parse, not a long option"
        );
        assert_eq!(g.value_name.as_deref(), Some("port"));
        assert_eq!(g.value_kind, ValueKind::Required);
        // `-h` and `-help` are two different flags; both must survive.
        assert!(parsed
            .flags
            .iter()
            .any(|f| f.short() == Some('h') && f.value_kind == ValueKind::None));
    }

    /// The GCC/Clang glued-value convention satisfies every condition
    /// but case, and must survive untouched. `-oOUTFILE` is what forces
    /// the case test to read the whole token, not just the tail.
    #[test]
    fn the_glued_value_convention_is_never_repaired() {
        for row in [
            "  -Zscript       an unstable flag\n",
            "  -Dname         define a macro\n",
            "  -Tutf8         set the output encoding\n",
            "  -Idirectory    add to the include path\n",
            "  -Olevel        set the optimization level\n",
            "  -oOUTFILE      write output here\n",
            "  -DMACRO        define a macro\n",
        ] {
            let parsed = parse(row);
            assert!(
                parsed.flags.iter().all(|f| f.long().is_none()),
                "a correct glued-value parse was destroyed by {row:?}: {:?}",
                parsed
                    .flags
                    .iter()
                    .map(|f| f.spelling())
                    .collect::<Vec<_>>()
            );
        }
    }

    /// g++'s real rows, byte-exact (`corpus/aarch64-linux-gnu-g++-13/13.3.0/help.txt`).
    /// Atlas S-117: the swallowed name recovers because the row keeps its
    /// value spaced, one space before `<arg>`, unlike the glued-value
    /// convention's row above.
    #[test]
    fn gpps_spaced_x_options_recover_their_full_name_and_value() {
        let parsed = parse(concat!(
            "  -Xassembler <arg>        Pass <arg> on to the assembler.\n",
            "  -Xpreprocessor <arg>     Pass <arg> on to the preprocessor.\n",
            "  -Xlinker <arg>           Pass <arg> on to the linker.\n",
        ));
        for name in ["Xassembler", "Xpreprocessor", "Xlinker"] {
            let flag = flag_named(&parsed, name);
            assert!(flag.single_dash(), "-{name} is spelled with one dash");
            assert_eq!(flag.short(), None, "the fabricated -X is gone");
            assert_eq!(flag.value_name.as_deref(), Some("<arg>"));
            assert_eq!(flag.value_kind, ValueKind::Required);
        }
    }

    /// gcc's real row, byte-exact (`corpus/lto-dump/13.3.0/help.txt`):
    /// a wide, tab-carrying gap, not one space, separates `-Wtraditional`
    /// from its own description `[available in C, ObjC]` — a bracket that
    /// would otherwise read as this repair's placeholder shape. Guards
    /// the one-space bound in `spaced_value_placeholder`.
    #[test]
    fn a_wide_gap_before_a_bracketed_description_is_never_a_placeholder() {
        let parsed = parse("  -Wtraditional               \t\t[available in C, ObjC]\n");
        assert!(
            parsed
                .flags
                .iter()
                .all(|f| f.long() != Some("Wtraditional")),
            "a description's own bracket was read as a value placeholder: {:?}",
            parsed
                .flags
                .iter()
                .map(|f| f.spelling())
                .collect::<Vec<_>>()
        );
    }

    /// A capitalized description's first word is not a placeholder either
    /// — the whole reason the uppercase-word shape stays out of
    /// `spaced_value_placeholder` even though the detector counts it.
    #[test]
    fn a_capitalized_description_after_one_space_is_never_a_placeholder() {
        let parsed = parse("  -Xoption      Enable the option.\n");
        assert!(
            parsed.flags.iter().all(|f| f.long() != Some("Xoption")),
            "a description's own capitalized word was read as a value placeholder: {:?}",
            parsed
                .flags
                .iter()
                .map(|f| f.spelling())
                .collect::<Vec<_>>()
        );
    }

    /// `dbiprof`'s real option table, byte-exact. See docs/shapes.md
    /// S-035 and corpus/dbiprof/1.643/help.txt.
    const DBIPROF_TABLE: &str = concat!(
        "    -number=N        show top N, defaults to 10\n",
        "    -sort=S          sort by S, defaults to total\n",
        "    -reverse         reverse the sort\n",
        "    -match=K=V       for filtering, see docs\n",
        "    -exclude=K=V     for filtering, see docs\n",
        "    -case_sensitive  for -match and -exclude\n",
        "    -version         print version number and exit\n",
    );

    /// The defect the `=` split exists for: `-number=N` came out as
    /// `-n` + `"umber=N"` while the table's value-less rows came out
    /// right.
    #[test]
    fn dbiprofs_glued_value_long_options_keep_their_real_names() {
        let parsed = parse(DBIPROF_TABLE);
        for (name, value) in [
            ("number", "N"),
            ("sort", "S"),
            ("match", "K=V"),
            ("exclude", "K=V"),
        ] {
            let flag = flag_named(&parsed, name);
            assert!(flag.single_dash(), "-{name} is spelled with one dash");
            // `Flag::spelling` renders a required value with a space
            // (same convention as `--output=FILE` -> `--output FILE`).
            assert_eq!(flag.spelling(), format!("-{name} {value}"));
            assert_eq!(flag.short(), None);
            // Value spec survives the repair; `-match=K=V` splits at the
            // first `=` and keeps the rest verbatim.
            assert_eq!(flag.value_name.as_deref(), Some(value));
            assert_eq!(flag.value_kind, ValueKind::Required);
        }
        // The value-less rows in the same table are unchanged by the split.
        for name in ["reverse", "version"] {
            let flag = flag_named(&parsed, name);
            assert!(flag.single_dash());
            assert_eq!(flag.value_kind, ValueKind::None);
        }
    }

    /// `gcc`'s `-foffload=<targets>`, same family as `dbiprof`'s,
    /// exercising an uppercase value spec on the far side of the `=`.
    /// See corpus/gcc/13.3.0.
    #[test]
    fn gccs_glued_value_long_options_keep_their_real_names() {
        let parsed = parse(concat!(
            "  -foffload=<targets>      Specify offloading targets.\n",
            "  -print-file-name=<lib>   Display the full path to library <lib>.\n",
            "  -std=<standard>          Assume that the input sources are for <standard>.\n",
        ));
        for (name, value) in [
            ("foffload", "<targets>"),
            ("print-file-name", "<lib>"),
            ("std", "<standard>"),
        ] {
            let flag = flag_named(&parsed, name);
            assert!(flag.single_dash(), "-{name} is spelled with one dash");
            assert_eq!(flag.short(), None);
            assert_eq!(flag.value_name.as_deref(), Some(value));
        }
    }

    /// The glued-value convention shouts to the left of the `=`, so a
    /// genuine glued short with a `key=value` argument is still
    /// rejected. Ghostscript's `-sDEVICE=` (lowercase flag letter) is
    /// the hard case.
    #[test]
    fn the_glued_value_convention_is_never_repaired_when_it_carries_an_equals() {
        for row in [
            "  -sDEVICE=png16m   select the output device\n",
            "  -sOutputFile=out.png   write output here\n",
            "  -DMACRO=value     define a macro\n",
            "  -Wl,-rpath=/usr/lib   pass to the linker\n",
            "  -Ttext=0x100      set the text segment address\n",
        ] {
            let parsed = parse(row);
            assert!(
                parsed.flags.iter().all(|f| f.long().is_none()),
                "a correct glued-value parse was destroyed by {row:?}: {:?}",
                parsed
                    .flags
                    .iter()
                    .map(|f| f.spelling())
                    .collect::<Vec<_>>()
            );
        }
    }

    /// A spaced `key=value` argument stores byte-for-byte what
    /// `dbiprof`'s glued `-number=N` stores; only condition 7's raw-text
    /// scan tells them apart.
    #[test]
    fn a_spaced_key_value_argument_is_never_a_long_option() {
        for row in [
            "  -e var=value    set an environment variable\n",
            "  -o key=val      set a mount option\n",
            "  -v var=val      assign an awk variable\n",
        ] {
            let parsed = parse(row);
            assert!(
                parsed.flags.iter().all(|f| f.long().is_none()),
                "a spaced value was glued into a name by {row:?}: {:?}",
                parsed
                    .flags
                    .iter()
                    .map(|f| f.spelling())
                    .collect::<Vec<_>>()
            );
        }
    }

    /// `_` separates words inside a name exactly as `-` does:
    /// `-case_sensitive` used to come out as `-c` carrying
    /// `"ase_sensitive"`, a short flag `dbiprof` never documents.
    #[test]
    fn an_underscored_name_is_recovered_from_the_table_it_shares() {
        let parsed = parse(DBIPROF_TABLE);
        let flag = parsed
            .flags
            .iter()
            .find(|f| f.long() == Some("case_sensitive"))
            .unwrap_or_else(|| {
                panic!(
                    "-case_sensitive was not recovered: {:?}",
                    parsed
                        .flags
                        .iter()
                        .map(|f| f.spelling())
                        .collect::<Vec<_>>()
                )
            });
        assert!(flag.single_dash(), "it is spelled with one dash");
        assert_eq!(flag.short(), None, "the fabricated -c is gone");
        assert_eq!(flag.value_kind, ValueKind::None);
        assert_eq!(
            flag.description.as_ref().map(|d| d.as_str()),
            Some("for -match and -exclude")
        );
        // Fabricated short must not survive under any other flag.
        assert!(
            !parsed
                .flags
                .iter()
                .any(|f| f.short() == Some('c') && f.long().is_none()),
            "the invented -c is not left behind"
        );
    }

    /// The ffmpeg `AVOption` table is 97% of the underscore population;
    /// its `<int>`/capability-column value spec already lives in the
    /// description, so the repair must move the name and leave the
    /// description untouched. Rows byte-for-byte from `ffplay --help`
    /// (6.1.1-3ubuntu5). See docs/shapes.md S-035.
    #[test]
    fn an_avoption_row_takes_its_type_as_value_and_drops_the_capability_column() {
        const AVOPTIONS: &str = concat!(
            "AVCodecContext AVOptions:\n",
            "  -is_avc            <boolean>    .D.V..X.... is avc (default false)\n",
            "  -skip_top          <int>        .D.V....... number of macroblock rows at the top which are skipped (from INT_MIN to INT_MAX) (default 0)\n",
            "  -threads           <int>        ED.VA...... set the number of threads (from 0 to INT_MAX) (default 1)\n",
        );
        let parsed = parse(AVOPTIONS);
        for (name, value, spec) in [
            ("is_avc", "<boolean>", "is avc (default false)"),
            (
                "skip_top",
                "<int>",
                "number of macroblock rows at the top which are skipped (from INT_MIN to INT_MAX) (default 0)",
            ),
            // Control: no underscore, recovered on the parser as it
            // stands.
            (
                "threads",
                "<int>",
                "set the number of threads (from 0 to INT_MAX) (default 1)",
            ),
        ] {
            let flag = parsed
                .flags
                .iter()
                .find(|f| f.long() == Some(name))
                .unwrap_or_else(|| {
                    panic!(
                        "-{name} was not recovered: {:?}",
                        parsed
                            .flags
                            .iter()
                            .map(|f| f.spelling())
                            .collect::<Vec<_>>()
                    )
                });
            assert!(flag.single_dash());
            assert_eq!(flag.value_name.as_deref(), Some(value), "-{name} value");
            assert_eq!(
                flag.description.as_ref().map(|d| d.as_str()),
                Some(spec),
                "-{name} kept the capability column"
            );
        }
    }

    /// An underscore in the swallowed text is not on its own a licence
    /// to read a long option; each row here is a correct parse, refused
    /// by a different condition.
    #[test]
    fn an_underscore_alone_never_buys_the_long_reading() {
        for (row, refused) in [
            // Condition 5: glued-value convention shouts, and an
            // underscored macro name shouts with it.
            ("  -DFOO_BAR         define a macro\n", "DFOO_BAR"),
            ("  -DMAX_PATH=4096   define a macro\n", "DMAX_PATH"),
            // Condition 5 again, whole token: only the argument shouts.
            ("  -oOUT_FILE        write output here\n", "oOUT_FILE"),
            // Condition 7: a spaced value never occurs glued.
            ("  -o out_file       write output here\n", "out_file"),
            // Condition 3: name half still can't carry value-spec
            // punctuation.
            ("  -d item_a[,...]   a list\n", "item_a"),
            ("  -b some_path/name a path\n", "some_path/name"),
            // Condition 4: one character of name is still not a name.
            ("  -s_               a stray\n", "s_"),
        ] {
            let parsed = parse(row);
            assert!(
                parsed.flags.iter().all(|f| f.long() != Some(refused)),
                "{row:?} was read as the long option -{refused}: {:?}",
                parsed
                    .flags
                    .iter()
                    .map(|f| f.spelling())
                    .collect::<Vec<_>>()
            );
        }
    }

    /// Declared out-of-scope misses, asserted rather than described so
    /// they stay checked. `ip`'s bracketed abbreviation
    /// (`-h[uman-readable]`) is no longer one of them — the grammar's
    /// abbreviation model reads the bracket directly now, before this
    /// repair ever runs.
    #[test]
    fn the_declared_out_of_scope_misses_stay_missed() {
        // A tail that ends at the `=` with nothing after it: refused
        // outright rather than read as either a boolean or an empty value.
        let parsed = parse("  -foo=   an empty value spec\n");
        assert!(
            parsed.flags.iter().all(|f| f.long() != Some("foo")),
            "an empty value spec has no measured reading"
        );
        // `sg_emc_trespass` glues the layout's own colon onto the flag, so
        // the tail is `"r:"` and is not an option name.
        let parsed = parse("    -hr: Set Honor Reservation bit\n");
        assert!(
            parsed.flags.iter().all(|f| f.long() != Some("hr")),
            "a tail carrying punctuation is not a name"
        );
    }

    /// A synopsis-sourced cluster is indistinguishable from a long
    /// option on every condition but source; condition 1 alone keeps
    /// the bundled-short population out.
    #[test]
    fn a_synopsis_sourced_bundle_is_never_read_as_a_long_option() {
        let parsed = parse("usage: rpcbind [-adhilswfr]\n");
        assert!(
            parsed.flags.iter().all(|f| f.long() != Some("adhilswfr")),
            "the bundle belongs to parse_bundled_shorts, not to this repair: {:?}",
            parsed
                .flags
                .iter()
                .map(|f| f.spelling())
                .collect::<Vec<_>>()
        );
    }

    /// A spaced value is indistinguishable from a glued one once
    /// stored; the raw text decides (condition 7).
    #[test]
    fn a_spaced_value_is_never_read_as_a_long_option() {
        let parsed = parse("  -g port    wait gdb connection to 'port'\n");
        assert!(
            parsed.flags.iter().all(|f| f.long().is_none()),
            "only a glued token may be repaired: {:?}",
            parsed
                .flags
                .iter()
                .map(|f| f.spelling())
                .collect::<Vec<_>>()
        );
    }

    /// The two families that share the `short && !long && value_name`
    /// fingerprint stay disjoint: a repeated-character flag is handed to
    /// the other repair and a one-character tail is claimed by neither.
    #[test]
    fn the_repeat_and_short_tail_families_are_not_claimed_here() {
        // `-vvv` satisfies every other condition; condition 6 hands it off.
        let parsed = parse("  -vvv       even more verbose\n");
        assert!(
            parsed.flags.iter().all(|f| f.long().is_none()),
            "a repeated-character run is the other repair's, and only when it has its boolean"
        );
        // One-character tail is the ambiguous population both repairs
        // decline (`rpcgen -Ss` and friends are half correct parses).
        let parsed = parse("  -ps        postscript\n");
        assert!(parsed.flags.iter().all(|f| f.long().is_none()));
    }

    #[test]
    fn is_option_name_tail_rejects_every_value_spec_shape() {
        assert!(is_option_name_tail("elp"));
        assert!(is_option_name_tail("one-insn-per-tb"));
        assert!(is_option_name_tail("utf8"));
        // `_` is a word separator inside a name, same footing as `-`.
        assert!(is_option_name_tail("ase_sensitive"));
        assert!(is_option_name_tail("ix_fmts"));
        // Leading, trailing and doubled separators are still names.
        assert!(is_option_name_tail("_err_detect"));
        // No letter at all is a glued numeric argument, not a name.
        assert!(!is_option_name_tail("4096"));
        assert!(!is_option_name_tail("_42"));
        assert!(!is_option_name_tail(""));
        // Every punctuation character a value spec leaks.
        for tail in [
            "r:",
            "tune=native",
            "item[,...]",
            "b{blocksize}",
            "a<b>",
            "path/name",
            "file.txt",
            "a,b",
        ] {
            assert!(!is_option_name_tail(tail), "{tail:?} is not an option name");
        }
    }

    #[test]
    fn token_is_uniformly_lowercase_reads_the_whole_token() {
        assert!(token_is_uniformly_lowercase("-help"));
        assert!(token_is_uniformly_lowercase("-one-insn-per-tb"));
        assert!(!token_is_uniformly_lowercase("-Zscript"));
        // Why the whole-token rule exists: lowercase flag letter, a
        // shouting argument glued on.
        assert!(!token_is_uniformly_lowercase("-oOUTFILE"));
    }

    // --- the anchored value recovery --------------------------------------

    /// `ffplay --help`'s `Main options:` table, byte-exact. `-help`'s
    /// `topic` value is restored, anchored against its run-mates and the
    /// literal phrase in the document; all four rows stay their own
    /// entities. See docs/shapes.md S-007 and corpus/ffplay/6.1.1/help.txt.
    const FFPLAY_MAIN_OPTIONS: &str = concat!(
        "Main options:\n",
        "-L                  show license\n",
        "-h topic            show help\n",
        "-? topic            show help\n",
        "-help topic         show help\n",
        "--help topic        show help\n",
        "-version            show version\n",
    );

    #[test]
    fn ffplays_help_row_recovers_its_topic_value_without_merging() {
        let parsed = parse(FFPLAY_MAIN_OPTIONS);
        // Every row is its own entity; this pass only writes
        // `value_name`/`value_kind` in place.
        for (name, dashes) in [
            ("h", Dashes::Single),
            ("?", Dashes::Single),
            ("help", Dashes::Single),
            ("help", Dashes::Double),
        ] {
            let flag = parsed
                .flags
                .iter()
                .find(|f| {
                    f.spellings
                        == [Spelling {
                            name: name.to_string(),
                            dashes,
                            negation: None,
                            abbrev: None,
                            keyword: None,
                        }]
                })
                .unwrap_or_else(|| {
                    panic!(
                        "no entity spelled exactly {dashes:?}{name} among {:?}",
                        parsed
                            .flags
                            .iter()
                            .map(|f| f.spelling())
                            .collect::<Vec<_>>()
                    )
                });
            assert_eq!(
                flag.value_name.as_deref(),
                Some("topic"),
                "{dashes:?}{name} should carry the recovered value"
            );
            assert_eq!(flag.value_kind, ValueKind::Required);
            assert_eq!(
                flag.description.as_ref().map(Text::as_str),
                Some("show help")
            );
        }
        // `-L` and `-version` must never be touched.
        assert_eq!(parsed.flags.len(), 6);
    }

    /// Recovery requires both halves of the anchor: a run-mate's value
    /// and the literal `<spelling> <value>` phrase in the document. A
    /// shared description alone must never be enough.
    #[test]
    fn a_value_is_never_recovered_without_its_own_literal_phrase_in_the_document() {
        let raw = concat!(
            "options:\n",
            "-h val               show help\n",
            "-help                show help\n",
            "--help val           show help\n",
        );
        let parsed = parse(raw);
        // `-help` never wrote "val" on its own row, so it stays bare.
        let bare_help = parsed
            .flags
            .iter()
            .find(|f| f.spellings.len() == 1 && f.spellings[0].name == "help")
            .unwrap_or_else(|| {
                panic!(
                    "no bare single-spelling -help entity in {:?}",
                    parsed
                        .flags
                        .iter()
                        .map(|f| f.spelling())
                        .collect::<Vec<_>>()
                )
            });
        assert!(bare_help.single_dash());
        assert_eq!(bare_help.value_name, None);
        assert_eq!(bare_help.value_kind, ValueKind::None);
        assert_eq!(
            parsed.flags.len(),
            3,
            "each row is (and stays) its own entity: {:?}",
            parsed
                .flags
                .iter()
                .map(|f| f.spelling())
                .collect::<Vec<_>>()
        );
    }
}
