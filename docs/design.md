# mandible — Design Specification

**A universal, interactive TUI reference for CLI tools, in Rust.**

> `mandible git` opens an explorable tree of every command, subcommand, and flag `git` has — with descriptions, not just names — plus a search bar that finds the flag you half-remember.

This document is the design reference and the build guide. Every claim about the
outside world in this document has been measured on a real machine; measurements
are collected in [Appendix A](#appendix-a--measured-baseline) and cited inline as
**[M-n]**. When a measurement contradicts an assumption, the measurement wins.

**Revision 4.** Revision 4 specifies the 0.5.0 entity schema and the sectioned detail pane (§4.5, §9.3). Revision 3 deleted the vendored spec catalog and the on-disk cache, and reorganized `--help` parsing around the *framework* that generated the text (§7 Tier A′, §7 Tier B, §11). Revision 2's changes from revision 1 are in [Appendix B](#appendix-b--what-changed-in-revision-2).

---

## Table of contents

1. [Product definition & non-goals](#1-product-definition--non-goals)
2. [Vision & UX flow](#2-vision--ux-flow)
3. [The core challenge: universal CLI introspection](#3-the-core-challenge-universal-cli-introspection)
4. [The intermediate representation](#4-the-intermediate-representation)
5. [The extraction model: authority, laziness, cost](#5-the-extraction-model-authority-laziness-cost)
6. [Execution safety policy](#6-execution-safety-policy)
7. [Extraction tiers, in detail](#7-extraction-tiers-in-detail)
8. [Crate & workspace architecture](#8-crate--workspace-architecture)
9. [TUI design](#9-tui-design)
10. [Search](#10-search)
11. [No cache](#11-no-cache)
12. [Implementation roadmap](#12-implementation-roadmap)
13. [Testing & the coverage harness](#13-testing--the-coverage-harness)
14. [Dependency table](#14-dependency-table)
15. [Packaging & distribution](#15-packaging--distribution)
16. [Open risks & honest caveats](#16-open-risks--honest-caveats)
17. [Investigated and deferred: local NL search](#17-investigated-and-deferred-local-nl-search)
- [How to read this document](#how-to-read-this-document)
- [Glossary](#glossary)
- [Appendix A — Measured baseline](#appendix-a--measured-baseline)
- [Appendix B — What changed in revision 2](#appendix-b--what-changed-in-revision-2)

---

## How to read this document

Sections 1 to 17 all take the same four-part shape, in this order. A section
that has nothing to say under a heading omits it rather than padding it.

- **Decides.** One sentence naming what this section is the authority on.
- **Rules.** The binding statements. If it is not here, it is not a rule.
- **Why.** The reasoning, and the measurement behind it where one exists.
- **Implemented in.** The paths that carry the rules out.

The two appendices keep their own shape. Appendix A is a table of
measurements and Appendix B is a historical record, and neither states a rule.

Section numbers are stable. They are cited from source comments, from
`AGENTS.md`, and from the man page, so a section is never renumbered and
never reordered. A section that dies keeps its number and says so.

## Glossary

The words below mean one specific thing here, and they are used in no other
sense anywhere in this repository.

- **Node.** One invocable command: `git`, or `git commit`. Nodes form a tree.
- **Entity.** One thing a node documents: a flag, a positional, a modifier,
  an environment variable, or a subcommand.
- **Spelling.** One written form of an entity, such as `-v` or `--verbose`.
  Several spellings can name one entity.
- **Tier.** One extraction strategy, tried in order. Tier A′ identifies the
  framework, Tier B parses `--help`, and later tiers degrade from there.
- **Framework.** The library that generated a tool's help text, such as clap,
  cobra or argparse. Parsing is keyed on the framework, never on the tool.
- **Shape.** A recurring visual form of help text, catalogued in
  `docs/shapes.md` with a stable `S-NNN` id.
- **Probe.** One contained execution of a tool to read its help output, under
  the argv allowlist in §6.
- **Verbatim.** The honest fallback: the tool's own text rendered untouched
  because no structure could be recovered.
- **Fabrication.** Structure reported that the tool's own text does not
  contain. The failure this project treats as most serious.
- **Provenance.** Which tier and which source produced a field.
- **Confidence.** A per-node score derived from how cleanly the parse ran.
- **Fixture.** Frozen bytes plus a contract under `corpus/`, replayed on every
  run.
- **xfail.** A fixture recording a defect that is reproduced and not yet
  fixed. It carries no snapshot.
- **Sweep.** A run of the extraction pipeline over every executable on `PATH`.
- **Oracle.** An instrument that judges a parse against the tool's own text,
  such as the existence check that catches fabrication.
- **Ratchet.** The list of size-lint exemptions in `scripts/ratchet.txt`,
  which may only shrink.
- **[M-n].** A citation to a measurement in Appendix A.

---

## 1. Product definition & non-goals

**Decides.** What mandible is, and what it will never become.

**Rules.**

1. mandible is a reference browser, not a command builder.
2. The user already knows roughly what they want. mandible shows the exact
   flag and its spelling, and lets the user copy it.
3. The mandible repository never contains per-tool logic. No
   `if tool == "docker"`, no vendored per-tool patch file, no tool-name-keyed
   special case in any tier.
4. Tool-specific knowledge lives in exactly two places: third-party
   structured catalogs consumed wholesale as data, and user-local override
   files that are never checked into this repository.
5. A change that would violate rule 3 is fixed by improving a general
   parser, adding a general extraction tier, or accepting the gap and
   showing it honestly in the UI.
6. mandible never executes the tool being documented.
7. mandible is not a shell completion engine.
8. mandible does not synthesize commands from natural language. See §17.
9. mandible does not promise perfect fidelity.

**Why.** Everything in this document is subordinate to the user's journey in
rule 2. The no-per-tool-logic invariant is the whole reason the tiered
design exists; a single exception starts the erosion. Carapace and similar
tools already cover shell completion, so mandible does not duplicate that
work. The extraction pipeline is best-effort by construction, so the UI's
job is to make the confidence level legible, not to hide it.

**Implemented in.** `mandible-extract/src/tier.rs`,
`mandible-extract/src/overrides/mod.rs`.

---

## 2. Vision & UX flow

**Decides.** The screen layout, the keybindings, and how a selection leaves
the TUI and lands on the user's shell prompt.

**Rules.**

```
$ mandible git
```

opens a full-screen TUI:

```
╭─ search ─────────────────────────────────────────────────────────────────────╮
│ › squash                                                                     │
╰──────────────────────────────────────────────────────────────────────────────╯
╭─ git ──────────────────────╮╭─ git › rebase ─────────────────────────────────╮
│ ▾ git                      ││                                                │
│   ▸ add                    ││  Reapply commits on top of another base tip     │
│   ▸ commit                 ││                                                │
│   ▾ rebase              ●  ││  DESCRIPTION                                    │
│     ▸ --onto               ││  If <branch> is specified, git rebase will      │
│   ▸ stash                  ││  perform an automatic git switch <branch>       │
│   ▸ merge                  ││  before doing anything else. …                  │
│                            ││                                                │
│                            ││  FLAGS                                          │
│                            ││  -i, --interactive     Make a list of commits   │
│                            ││                        about to be rebased      │
│                            ││      --autosquash      Auto-move fixup! commits │
│                            ││  -S, --gpg-sign[=KID]  GPG-sign commits         │
│                            ││                                                 │
│                            ││  carapace · structure ✓ · prose ✓               │
╰────────────────────────────╯╰────────────────────────────────────────────────╯
 ↑↓ move   → expand   / search   y copy   ? help   q quit
```

**Layout.** Vertical: search bar (3 rows) / body (fill) / status bar (1 row).
Body horizontal: tree pane / detail pane. The tree pane is
`Constraint::Min(24)` and the detail pane fills the remainder, never a
percentage split. How the layout gives way as the terminal shrinks
(stacked panes, hidden summaries, man-layout rows, the too-small screen) is
decided in one place, §9.4.

**Design principles.**

- **One accent color, used sparingly**: the selected row, and flag names in
  the detail pane. Everything else neutral — dim gray for hints and
  summaries, default foreground for names. No color as decoration.
- **Consistent indentation.** Each tree depth is exactly 2 cells; expanding
  changes only the chevron glyph (`▸`/`▾`), never the row's horizontal
  layout.
- **Breadcrumbs in the detail pane header**, always showing the full path
  (`git › rebase`), so context survives scrolling.
- **Provenance is legible, not decorative.** The footer names the
  contributing sources and whether structure and prose each came from a
  trusted source.
- **Rounded borders** (`BorderType::Rounded`), consistent 1-cell padding, no
  nested boxes.

**Flags are not tree rows.** Flags live in the detail pane and stay
independently searchable and addressable (§4.3, §10): the tree is for
structure, search is for flags.

**Interaction model.**

| Key | Action |
|---|---|
| `↑`/`↓`, `k`/`j` | Move tree selection |
| `PgUp`/`PgDn` | Move tree selection 10 rows; scroll the focused detail pane one screenful |
| `Home`/`End` | First or last visible tree row; top or bottom of the focused detail pane |
| `→`/`Enter`/`l` | Expand (triggers lazy extraction if the subtree is unfilled). `Enter` accepts instead under `--print-selection`, below |
| `←`/`h` | Collapse, or jump to parent if already collapsed |
| `/` | Open the search box, with the keyword already in effect if there is one. `Enter` in the box jumps to the first match and focuses the commands list, keeping the keyword and filter |
| `Esc` | In layers: close the `?` popup; else, if the detail pane is scrolled sideways, return to column 0; else clear the search keyword and filter, the cursor staying on its row. In the search box, `Esc` cancels the search and the cursor returns to the row it was on before `/` |
| `Tab` | Move focus between tree and detail pane (detail pane scrolls with `↑↓`). In the search box, take the dim suggestion (§10). In the `?` pop-up, switch between its keys and settings tabs (§9.5) |
| `t` | Verbatim view: show the tool's own `--help` output, the bytes this node was parsed from, instead of the parse |
| `w` | Wrap or scroll sideways in the view on screen (§9.4). Each view keeps its own state |
| `s` | Sort the focused pane A to Z (§9.3 rule 20). The detail pane cycles the tool's order, A to Z within each section, A to Z over each section; the commands pane switches between the tool's order and A to Z |
| `h`/`l`/`←`/`→` (detail pane focused) | Scroll sideways, 8 columns a press, while the view is not wrapping |
| `n`/`p` | While a search is active: select the next or previous matching entity on the selected command's page and scroll it into view, wrapping at the ends |
| `y` | Copy: the selected flag's spelling, or the node's full command path |
| `?` | Open the pop-up on its keys tab; `?` or `Esc` closes it. Its settings tab changes the settings of §9.5, with `↑`/`↓` to choose a row and `←`/`→` to change it |
| `r` | Reload what you are looking at, in the background. On a command's page that command is read again at user urgency and then its subcommands at walk urgency; on the tool's root page the whole tool is extracted again, preserving expansion, selection, filter and view mode, abandoning the in-flight warming cascade and restarting it. A command whose last read timed out gets a 2-minute limit. A second `r` while it runs does nothing, and the page stays usable until the new result replaces it |
| `q`, `Ctrl-C` | Quit |
| Mouse | Click row selects; click chevron toggles; wheel scrolls the pane under the cursor |

Command letters work in either case, so Caps Lock never disables a key;
text typed into the search box keeps its case. A key is never bound so that
its meaning depends on case, so no two bindings differ only by case.

`t` shows the output of the probes the node's page was parsed from, both
streams, kept in memory when the fill finished, and a failed fill keeps its
output too. It never runs a probe on the UI thread. Kept output totals at
most 64 MB per session. Past that the entries least recently filled or
viewed are dropped, and a node with nothing kept is read again in the
background as a forced user request, the pane saying it is loading. A
whole-tool `r` discards the kept output with the page and fills it again. §6 rule 0
applies unchanged in this mode: `pkill --help` is shown, but
`pkill something --help` stays refused exactly as in the extraction
pipeline.

No tool process runs on the UI thread. Fills, the verbatim view's fetch and
`r` all run on background threads and reach the screen through channels the
event loop polls.

**Handing the command over: `--print-selection`.** `mandible
--print-selection <tool>` browses identically, except that `Enter`
accepts: it prints the selected node's full command path, plus the
selected flag's spelling when search landed on one, to stdout and exits.
`→`/`l` still expand. `q`/`Ctrl-C` still quit, printing nothing. Without
the flag, `Enter` is one of the three expand keys, unchanged.

**Accepting is bound to the focus, not to the key.** `Enter` accepts only
from browse focus, the tree or the detail pane. While the search box has
focus, `Enter` jumps to the first match, moves focus to the tree, and keeps
the keyword and the filter.

Stdout carries the composed line and nothing else. The UI draws on stderr
in this mode, and the OSC-52 clipboard fallback and the color-support
check use that same stream (`mandible-tui`'s `terminal::Sink`).

The spelling composed is the long form where the tool documents one, else
the short letter, always the affirmative form (`--color`, never the
un-runnable `--[no-]color`). No value placeholder is appended.

`mandible --shell-init bash|zsh` prints the binding that closes the loop:
for bash a `bind -x` function assigning `READLINE_LINE`/`READLINE_POINT`,
for zsh a zle widget assigning `BUFFER`/`CURSOR`, both on `Ctrl-X m`,
readline's own extension prefix, unbound in either shell by default. It
reads the first word already on the line as the tool to open, and replaces
the line with what comes back.

**Why.** `y` is not a nice-to-have. Looking up a flag in order to type it
is the terminal step of the core journey, and a reference tool that cannot
hand you the string makes you retype it.

`t` is the escape hatch for the one failure mode the rest of this
document's honesty machinery cannot signal: a grammar that misreads a
layout and produces a plausible tree is indistinguishable from one that
read it correctly, until a human reads the tool's real output beside ours
[M-10]. Rather than reserve that check for the coverage harness, `t` puts
it one key away for every user, on every node. It shows the kept bytes
rather than probing again because a second probe ran on every row the
cursor crossed: 40 downs on `git` left a 3.2 s backlog, and `git
filter-branch -h` sleeps 10 s by its own design. The kept bytes are also
the document the page was parsed from, not a later run of it. The
budget bounds the cost across a warmed tree. Nothing persists between
sessions, so the on-disk cache's staleness argument (§11) does not apply.

The journey `y` serves ends at the prompt, and the clipboard is one paste
short of it. `--print-selection` closes that gap.

A key that is a search box's only commit key cannot be reassigned, since
that would leave `Esc` as the sole way out of the box. The flag journey
therefore ends one `Enter` later than the tree selection it made: the
first closes the search, the second accepts what search landed on.

A TUI cannot type into the shell that launched it, so the shell reads the
line back through a command substitution and puts it on its own prompt.
That requires stdout to carry the composed line and nothing else, a
property of the whole program rather than the renderer. A stray escape
sequence on stdout here is not cosmetic; it is a corrupted command on
someone's prompt.

`git` alone carries 2,999 flags [M-1]; putting them in the tree makes the
tree useless.

The tree pane holds `Constraint::Min(24)` rather than a percentage split
because at 80 columns a 35% tree pane leaves too few usable cells for a
name plus a summary after borders and depth indentation [M-7].

The line is handed over to be edited, and a literal `FILE` in it is worse
than a flag left unfinished.

**Implemented in.** `mandible-tui/src/event.rs`,
`mandible-tui/src/layout.rs`, `mandible-tui/src/clipboard.rs`,
`mandible-tui/src/terminal.rs`, `mandible/src/app_runner.rs`,
`mandible/src/shell_init.rs`.

---
---

## 3. The core challenge: universal CLI introspection

**Decides.** Why no single source can supply a tool's structure, and what
follows from that.

**Rules.**

There is no universal, machine-readable standard through which CLI tools
expose their own structure. Unlike OpenAPI for HTTP APIs, nothing
equivalent ships with most binaries.

What exists is a fragmented set of partial mechanisms. Their measured
coverage:

| Mechanism | Reality on a real machine |
|---|---|
| **carapace-spec catalog** (declarative YAML, hundreds of tools) | 740 tools, 48,224 flag descriptions in the vendored snapshot. `git` 279 nodes / 2,999 flags / 2,979 with prose; `docker` 162/836/836; `gh` 249/1,061/1,061 [M-1]. Zero subprocesses, works on Windows. |
| **cobra `__complete`** (Go: kubectl, docker, gh, helm) | Works, and is version-accurate. Flags require a *second* probe with `"-"` [M-2]. The empty-word probe returns subcommands **plus the command's own `ValidArgsFunction` output** — live user data at a leaf — so only fully-described candidate lists may be read as subcommands [M-2a]. Descriptions are terse. Cost: one subprocess per node per probe [M-3]. |
| **clap `CompleteEnv`** (`COMPLETE=zsh <tool>`) | **Near-absent in the wild**, and since removed as a source. `ripgrep` errors; `cargo` prints ordinary help [M-4]. Detection had no protocol-guaranteed signal, so on a PATH sweep it matched ten tools of which none were clap — see §7 Tier E. |
| **`<tool> completion bash\|zsh`** | Common. But bash scripts typically *compute* candidates at runtime (`$(git ls-files)`), so static parsing recovers less than it appears. zsh `_arguments` blocks are the description-bearing form and the higher-value target. |
| **man pages** (`mdoc(7)` semantic, `man(7)` prose) | Prose-rich, structure-poor, and **absent on many systems**: this test container has 31 `man1` pages and none for `git` or `curl` [M-5]. `libmandoc` is not a shipped library on Linux [M-6]. |
| **`--help`** | Universal, and the only thing every tool has everywhere. Also the messiest: output may go to **stderr** and the exit code may be **non-zero** [M-8]. |

The design goal is a tiered pipeline that merges the best available source
per field, and degrades visibly rather than silently.

Every tier normalizes into one schema. The TUI, the search index, and the
cache never know which tier produced a field.

**Why.** The absence of a standard is a fact about the ecosystem, not a gap
to architect around. Any design that pretends otherwise degrades into
per-tool patches. Normalizing every tier into one schema is what makes "no
monkeypatching" real, and it is what lets a later tier be added without
touching the UI.

**Implemented in.** `mandible-core/src/node.rs`,
`mandible-core/src/entity.rs`, `mandible-core/src/merge.rs`.

---

## 4. The intermediate representation

**Decides.** The schema every extraction tier must produce: the node and
entity shapes, text sanitization, provenance, addressing, and merge.

**Rules.**

```rust
/// mandible-core: the shared schema every extraction tier must produce.
/// Every public struct here is `#[non_exhaustive]`: downstream crates
/// build through a constructor and assign the public fields, which is what
/// lets 0.5.x add fields (§4.5's remaining stages each do) without a
/// breaking release.
pub struct CommandNode {
    pub name: String,
    pub aliases: Vec<String>,
    pub summary: Option<Text>,          // one-line hint
    pub description: Option<Text>,      // long-form prose
    pub usage: Vec<Text>,               // raw usage patterns, kept verbatim
    /// Every documented item this node carries — flags, positionals,
    /// modifiers, environment variables — as one kind-tagged vector,
    /// in document order within each kind (§4.5). Read one kind through
    /// `flags()`, `positionals()` or `entities_of(kind)`.
    pub entities: Vec<Entity>,
    pub subcommands: Vec<CommandNode>,
    pub examples: Vec<Example>,         // verbatim; drawn last (§9.3)
    pub deprecated: Option<Text>,       // Some(reason) when deprecated
    /// True when this node's children are known-complete. False means the
    /// subtree has not been extracted yet (see §5, lazy extraction).
    pub children_filled: bool,
    pub provenance: Provenance,
}

pub enum ValueKind { None, Required, Optional }

pub struct Example { pub text: Text }  // the block exactly as printed
```

### 4.5 One entity kind, not four parallel vectors

The 0.5.0 schema replaces `Flag`/`Positional` (and the never-built modifier
and env-var vectors they would have implied) with one entity type:

```rust
pub struct Entity {
    pub kind: EntityKind,
    /// Every documented spelling, in document order. Dissolves the
    /// multi-spelling bug: ffplay documents `-h`, `-?`, `-help`, `--help`
    /// as one row and today's `short: Option<char>` + `long:
    /// Option<String>` can hold only two of the four.
    pub spellings: Vec<Spelling>,
    pub value_name: Option<String>,
    pub value_kind: ValueKind,
    /// How an optional value joins its flag, as the flag's own row writes
    /// it: `Equals` (`--color[=WHEN]`, also written `--color=[WHEN]`),
    /// `Glued` (`-O[N]`) or `Separate` (argparse's `--foo [FOO]`). A
    /// required value records `Glued` (`-Z<type>`) or `Equals`
    /// (`--suffix=SUFFIX`). `None` when the source does not say.
    pub optional_join: Option<OptionalJoin>,
    /// The two ends of a range row, `-0 ... -9`. Private: set through
    /// `set_range`, which refuses a start that is not one of `spellings`.
    range: Option<SpellingRange>,
    pub choices: Vec<Choice>,
    pub description: Option<Text>,
    pub group: Option<String>,
    pub see_also: Vec<Text>,
    /// An environment variable documented on this entity's own row — a
    /// `[env: FOO]` annotation or an override file's `env_var` key. This
    /// is a *cross-reference a flag carries*, distinct from an
    /// `EntityKind::EnvVar` entity, which is a variable documented as an
    /// item in its own right.
    pub env_var: Option<String>,
    pub provenance: Provenance,
    // ... plus the flags carried over from the type this replaced:
    // repeatable, required, deprecated, inherited, default.
}

pub enum EntityKind { Flag, Positional, Modifier, EnvVar }

/// One enumerated value an entity may take. `name` is a bare identifier —
/// searched and compared, the same convention `Spelling::name` follows —
/// and never carries the tool's scope-flag decoration; a choice the tool
/// prints as `<empty>` keeps that literal name. `description` is
/// `Text`, sanitized through the same §4.1 boundary as every other string
/// the IR carries from tool output; it is `None` for the common bare-list
/// case (`tar --quoting-style`'s `literal`/`shell`/`c`/...) and `Some` when
/// the tool documents one per value (ffmpeg/ffplay's AVOption constants).
pub struct Choice { pub name: String, pub description: Option<Text> }
```

`short()`, `long()`, `negation()`, `negatable()`, and `single_dash()` are derived from
`spellings` by shape, never stored: two dashes is long, one dash is long
when the name is longer than a single character (`-help`, `-vv`, `-CC`) and
short otherwise. A one-character single-dash spelling is a short flag,
because `-x` is `-x` whichever slot a previous schema filed it under.

A range row names a run of flags by its two ends and computes nothing
between them. Its head is exactly `<flag> <sep> <flag>`, the separator being
`..`, `...`, `…` or the word `to`, optionally followed by `, <name>` items
(`-0 to -9, -11`). The entity keeps the author's names in `spellings`,
start included and in the author's order, and `range` holds `{ start, end }`
with `start` one of the spellings. `-1 .. -9` is one flag `-1` whose range
ends at `-9`, never nine flags and never one flag with nine aliases. A head
carrying a value, a bracket or an `=` is not a range. A range never joins
the alias-pair fold. See `docs/shapes.md` S-181.

A dashless kind carries exactly one `Spelling`, and that bare name is the
whole of its spelling: a positional's `pathspec`, a modifier letter, a
variable name. It has no `short()`/`long()`; `primary_name()` reads it.
`repeatable` covers both notations for "may be given more than once" — a
flag accepted repeatedly, and a positional written with an ellipsis
(`<pathspec>...`) — so the ellipsis needs no field of its own.

`Spelling`'s shape:

```rust
pub struct Spelling {
    pub name: String,
    pub dashes: Dashes,   // None | Single | Double
    pub negation: Option<Negation>,   // None | NoPrefix | Bang
    /// `Some(n)` when the tool documents an abbreviation bracket — the
    /// minimum accepted prefix length: `-r[esolve]` is `name: "resolve"`,
    /// `abbrev: Some(1)`; `-rc[vbuf]` is `name: "rcvbuf"`, `abbrev:
    /// Some(2)`. `None` for every other spelling.
    pub abbrev: Option<usize>,
    /// The word a tool writes after a short option to name one setting:
    /// `-e decode-fds=SET, --decode-fds=SET` is `-e` with keyword
    /// `decode-fds` and the long spelling, one value `SET`. `None` for
    /// every other spelling; absent from a snapshot unless set.
    pub keyword: Option<String>,
}
```

`keyword` makes the short spelling a different spelling from a bare `-e`.
`render`, `typed` and `written` give `-e decode-fds`, the page draws it as
`-e decode-fds=SET` on the row's `or` line beside `--decode-fds=SET`, search
finds it by `-e` or `decode-fds`, and `short()` and `key()` never read it as
the short `-e`. The row is read only when both spellings name the same value
text. See `docs/shapes.md` S-290.

`negation` is how the tool writes a flag's inverse, one field with two kinds.
`NoPrefix` is the `no-` prefix, drawn `--[no-]name`: `--name` and `--no-name`
are both spelled. `Bang` is a `!` typed before the flag (iptables:
`iptables -A INPUT ! -p tcp` inverts the test), drawn `[!]` once before the
row's spellings, as the tool wrote it: `[!] -p, --protocol proto`. A `[!]` row
sets `Bang` on every spelling it names. `Bang` adds no spelling and no
search form (there is no `--no-protocol`). `expected.snap` stores each
spelling as the tool wrote it, `[!] -p`; a cached tree that still carries the
boolean `negatable` reads as `NoPrefix`. See `docs/shapes.md` S-254.

One constraint carries over from `Flag::negatable` and `Flag::single_dash`:
the searched/copied name never smuggles punctuation. `-h`, `-?`, `-help`,
`--help`, `--[no-]foo` are all representable as name plus rendering
metadata, never as a name containing dashes or brackets; `abbrev` extends
the same rule, so `name` is always the full word (`"resolve"`, never
`"r[esolve]"` or the bare prefix `"r"`). `Spelling::render` reproduces the
bracket form a tool actually printed; `key()`/`short()`/`long()` address
the full name regardless of how much of it a row abbreviated, so `ip`'s
`-r[esolve]` and `-rc[vbuf]` key as `Long("resolve")` and `Long("rcvbuf")`,
two different flags rather than one flag's two readings — see
`docs/shapes.md` S-006.

Rules that govern the migration:

- **`#[non_exhaustive]` lands in the same pass.** It blocks cross-crate
  struct literals — 61 sites at the time of the decision — and the entity
  migration rewrites those same sites anyway.
- **Sequence: one kind at a time** — flags, then positionals, then
  modifiers, then env vars. The two relocation stages (flags,
  positionals) move existing data into the one vector and leave every
  corpus snapshot byte-identical, so a snapshot diff there means the code
  is wrong, never the fixture; `FlagSnapshot` now writes one `spellings`
  key holding every rendered `Spelling` in document order, while
  `PositionalSnapshot` keeps its original shape, since a positional never
  had a slot contest to dissolve. The two emission stages (modifiers, env
  vars) recover items no tier produced before, so a snapshot gaining one is
  the stage working; a fixture may move only when its own tool documents
  that kind, which the new section's `skip_serializing_if` makes
  structural. Neither emission stage may reshape a frozen snapshot section
  to make room.
- **Env vars are strict-sections-only**: an `EntityKind::EnvVar` may be
  produced only from a row under an explicitly labeled environment heading.
  Never scavenged from ALL_CAPS words in prose — `PATH`, `FILE`, `TERM`
  placeholders are exactly the fabrication class §13.1e's family detectors
  exist to catch. A tool documenting env vars only in its man page gets no
  ENVIRONMENT section; mandible renders the author's documented surface,
  it does not claim completeness (§1). No inferred env-to-flag
  cross-references: `see_also` is populated only from explicit statements.
- **Display contract** for each kind is §9.3's; the two sections change
  together.

**The argfile sigil flag.** The GNU-binutils/LLVM/JDK response-file
convention — `@<file>`, `@<filename>`, `@FILE` — is a `Flag`
(`EntityKind::Flag`), never a positional and never its own kind: an option
parser splices the named file's contents into `argv` in place of this
token, and the row is position-independent and repeatable, which is what a
flag is for (`docs/shapes.md` S-021). It is modeled as one
`Spelling { name: "@", dashes: Dashes::None }` with `value_name` the row's
own placeholder kept verbatim and `value_kind: Required`. Its `Spelling`
carries no dash, the one deliberate exception every other `Flag`'s spelling
avoids, addressed by `FlagKey::Name("@")` — the same key a dashless kind
uses — so search and `--print-selection` reach it exactly as any other
flag.

### 4.1 `Text`: the sanitization invariant

**Every string that originates outside this process is a `Text`, never a
`String`.** `Text` is a newtype whose only constructor sanitizes:

```rust
impl Text {
    /// The ONLY way to build a Text from tool output. Strips C0 control
    /// characters and ANSI/OSC escape sequences, resolves backspace-overstrike
    /// (`_\bX` and `X\bX`, as emitted by rendered man pages), expands tabs to
    /// spaces, collapses runs of whitespace, normalizes newlines, and truncates
    /// to a hard cap.
    pub fn sanitize(raw: &str) -> Text;
}
```

This is an IR invariant, not a widget concern. Widgets are permitted to
assume `Text` is clean.

**Within the prose tier, reflowing is the rule and structure is the
exception.** A description is hard-wrapped to whatever width its author
wrote for, and the pane re-wraps it to its own, so those breaks are noise
that `sanitize` joins — the alternative is a re-wrap coming out ragged
against already-short lines. Some breaks are the author's meaning, though,
and are recognized per line against the paragraph the line sits in:

- **Indented deeper than the paragraph's base indent** (the smallest
  indentation any line in that paragraph carries), so a uniformly indented
  block is ordinary prose and reflows, and only a line indented within its
  block is structure.
- **A list row**: `- `, `* `, `+ `, `• `, `1. `, `1) `.
- **An example invocation**: an `Example:`/`e.g.` label followed by
  command-shaped text, by shape only, never a tool name (§1). The
  command-shape half of that test is what makes it safe: without it every
  prose sentence after an `Example:` label would qualify, so the
  recognizer deliberately misses `Example: cp src dst` rather than admit an
  ordinary sentence. A recognized row leaves the description and becomes one
  of the node's `examples`, label included.

A structural line keeps its break and its indentation relative to the
paragraph's base, clamped so a source documenting inside a wide table
cannot hand the pane an indent that leaves prose no room; the line after
one starts fresh. Everything else joins. The parser hands descriptions over
with source breaks intact, rather than pre-joining them, because the
decision belongs to the one place that can make it — text that still has
the breaks.

`Text` retains paragraph breaks (`\n\n`) and preserved single breaks for
the detail pane, which wraps each logical line at its own indent; the tree
pane collapses all of it to one line at render time. The `\n`-free
invariant a widget relies on is unchanged, since every newline in a `Text`
is one `sanitize` put there deliberately.

**Sanitization has two tiers, chosen by whose layout the text is.** The
second tier, `Text::sanitize_preserving_layout`, strips ANSI/OSC/DCS
escapes, stray carriage returns, and other C0 controls, and expands tabs to
spaces at 8-column stops. It does not collapse whitespace, trim, or unwrap
paragraphs, and is truncated to the same bound as `sanitize`.

Three paths take the layout tier, and no others: the raw pane (key `t`),
`CommandNode::usage`, and `CommandNode::unparsed`, the verbatim fallback §7
Tier B step 3 degrades to. Each of the three is handed one already-line-split
string at a time. Everything else that feeds the IR, descriptions above
all, goes through `Text::sanitize`, including a `Choice`'s own
`description` — there is no second, laxer path for text arriving nested
one level deeper. The rule that decides between the two tiers is ownership
of the layout, never the field: mandible sets prose, the author sets
everything shown as drawn.

**A usage form keeps the indentation its author gave it, and the pane
reproduces the alignment that indentation was drawn for.** A tool lines its
alternative invocation forms up against the `Usage:` label it printed in
front of the first one, and each continuation against its own `or:`/`or`
marker. Since `USAGE` is already the section heading, the pane drops both
kinds of label — which moves each form left by however many columns its
own label occupied, so every form shifts left by the first form's own
content column (its indentation plus the label), landing the first form at
the block indent with the rest kept at their positions relative to it, the
alignment the tool actually drew. A form indented less than that shift
clamps at the block indent rather than going negative, since once the
label it was drawn against is gone it cannot be aligned as drawn.
`CommandNode::usage` stores the author's own indentation; the compensation
is the pane's, computed per node.

A form's own program word counts as naming the node when it equals the
node's name, its basename after a final `/` does (`cp`'s own
`/usr/bin/cp`), or that basename equals the node name's prefix before the
node name's first `.` (`vim.basic`'s own `vim`). The pane replaces that
word with the node's name rather than leaving it and prepending the name
in front, which would print the tool's own name twice.

When no form names the node and every form opens with the same lowercase
program word (`tcpretrans.bt`'s forms all open `bpftrace`), that word is a
different program's name. The pane shows each form as printed, with no
name prefix. A form that opens with a program word the node's other forms
write before the node's name (`git log`'s `or: git show ...`) is shown the
same way.

The command path at the start of each form, from its first column through
the node's own name, is drawn in the accent style, which falls back to
bold under `NO_COLOR`. The rest of the line is plain. A form shown as
printed under a different program word has no accented part.

mandible probes tools by absolute resolved path, so a tool that echoes its
own `argv[0]` writes `Usage: /usr/bin/du` where a shell that found it via
`PATH` would see `Usage: du`. The rule above replaces that leading word
with the node's name, so the USAGE section reads `du`. A path the tool
prints anywhere else in the line is its own text and is left alone, and
the raw pane shows every line as captured.

The raw pane displays stdout and stderr both, labelled, even though §7
Tier B's parser reads only one of the two per its own rule (see that
section for why).

### 4.2 Provenance is per field, not per node

```rust
pub struct Provenance {
    /// Which sources contributed to this item, ordered by contribution.
    pub sources: SmallVec<[Source; 2]>,
    /// Set only when a heuristic tier produced this item.
    pub confidence: Option<f32>,
}

pub enum Source {
    NativeDynamic { protocol: &'static str },  // "cobra-dunder-complete"
    KnownSpec { provider: &'static str },      // "carapace", "withfig"
    CompletionScript { shell: &'static str },
    ManPage { format: ManFormat },             // Mdoc | Man
    HelpText,                                  // a structured block: table, .TP, ...
    HelpTextSynopsis,                          // a usage line — spellings, never prose ([M-15], §13.1b)
    UserOverride,
}
```

Provenance lives on `CommandNode` and each `Entity` individually, and the
detail pane's footer summarizes:
`carapace + help-text · structure ✓ · prose ✓`.

### 4.3 Addressing: `NodeRef`

```rust
pub enum NodeRef {
    Command(Vec<String>),                 // ["git", "rebase"]
    Flag { path: Vec<String>, key: FlagKey },   // ["git","rebase"] + --interactive
}
```

Paths are name-based, which is fine for commands but insufficient for
search results, which must point at any entity a node carries — a flag, or
a dashless positional/modifier/env-var addressed by `FlagKey::Name` (§10).
`NodeRef` is the single addressing type used by search, the clipboard, and
the cache.

Resolution walks `subcommands` by exact name match at each level, and must
not contain a "skip any segment equal to the current node's name"
shortcut, which would silently mis-resolve a subcommand sharing its
parent's name.

### 4.4 Merge: two axes of authority

Each source declares two authority levels, and merge resolves per field
against the relevant one:

```rust
pub struct Authority {
    /// Trust for names, nesting, arity, which flags exist.
    pub structural: u8,
    /// Trust for descriptions, summaries, examples.
    pub prose: u8,
}
```

| Source | structural | prose | Why |
|---|---|---|---|
| `UserOverride` | 255 | 255 | Explicit user intent always wins |
| `NativeDynamic` | 200 | 40 | Version-accurate structure; terse or absent prose |
| `CompletionScript` | 150 | 30 | Accurate names; prose rarely present |
| `KnownSpec` (carapace) | 120 | 200 | Curated and prose-rich, but a snapshot that can lag the installed version |
| `ManPage` | 60 | 180 | Excellent prose, weak/partial structure |
| `HelpText` | 80 | 120 | Always available; both axes heuristic |

Merge rules:

- A field is taken from the contributing source with the highest authority
  on that field's axis. Ties break toward the earlier contributor.
- `None`/empty never displaces a value, regardless of authority.
- Flags unify by alias pairing, not by long-name equality alone, since
  sources legitimately emit a flag's short and long forms as separate
  items — `gh __complete pr -` returns `--repo` and `-R` as distinct rows
  with identical descriptions [M-2]. Pairing runs before merge: within a
  node, items whose descriptions match exactly and whose short/long slots
  are complementary unify into one `Flag`.
- Subcommands merge recursively by name.
- `children_filled` is the logical OR of contributors.

**Why.** Every public `CommandNode` field is `#[non_exhaustive]`, which
blocks cross-crate struct literals. The entity migration rewrote those same
61 call sites anyway, so `#[non_exhaustive]` landed in the same pass.

A single `\n` inside a `ratatui` `Span` shifts cells and eats a pane
border. A prior implementation's two widget-level fixes both had to be
reverted, since the IR has three consumers (tree, detail pane, clipboard)
and a widget-level fix can only patch one. This is why sanitization is an
IR invariant rather than a widget concern.

Within the prose tier, a re-wrap of already-short lines against a source's
own hard-wrapped breaks comes out ragged, which is why those breaks are
treated as noise and joined. The example-invocation recognizer requires
command-shaped text after an `Example:`/`e.g.` label, rather than any
sentence, because without that test every prose sentence after such a
label would qualify. The parser hands descriptions over with source breaks
intact, rather than pre-joining them, because the decision belongs to the
one place that can make it: text that still has the breaks.

Prose is mandible's to set, so its source line breaks are noise and
`Text::sanitize` unwraps them. A synopsis and a raw `--help` dump are the
author's own layout, and collapsing them destroys information the reader
came for. `Text::sanitize_preserving_layout` still strips escapes and
stray carriage returns, since a raw escape or a lying `\r` could still
scramble the reader's terminal, and it still expands tabs, since `ratatui`
gives a bare `\t` zero display width. The layout tier's three paths follow
the same principle: the raw pane's whole job is showing the tool's own
bytes, `CommandNode::usage`'s synopses are content §9.3 already treats as
not mandible's to lay out, and `CommandNode::unparsed` exists to show the
author's document because mandible could not read it, so it is the raw
pane under a different label — text mandible has admitted it does not
understand is the last text it may silently reformat. This split was
verified by diffing the raw pane against independently captured `--help`
output for two real tools, byte-identical.

An earlier revision attached one `Provenance` to a node while merging
fields independently. After a three-tier merge the node's badge named
whichever tier landed first, while the flag descriptions underneath could
come from a different tier entirely. The badge lied, and since a badge
exists specifically as a trust signal, an inaccurate one is worse than
none.

An earlier revision merged with "first tier in priority order wins,"
correct only if priority equals fidelity. It does not: the tier with the
best structure is frequently not the tier with the best prose [M-1] and [M-2].

**Implemented in.** `mandible-core/src/node.rs`,
`mandible-core/src/entity.rs`, `mandible-core/src/text.rs`,
`mandible-core/src/provenance.rs`, `mandible-core/src/noderef.rs`,
`mandible-core/src/merge.rs`.

---
---

## 5. The extraction model: authority, laziness, cost

**Decides.** How extraction is scoped, sequenced and paced, and how a
partial failure and a filesystem-discovered child are handled.

**Rules.**

### 5.1 The cost problem, measured

Building a cobra tool's tree by recursive probing is not cheap: `docker`
takes 255 nodes, 232 subprocess spawns, 10.5 s; `gh` takes 196 nodes, 182
spawns, 11.6 s; both depth-capped at 3, roughly 40–65 ms per spawn [M-3].
That is with one probe per node. A correct cobra implementation needs two,
subcommands then flags [M-2], so uncapped depth and full recursion cost far
more.

### 5.2 The trait: one node at a time

The trait is node-scoped:

```rust
pub trait ExtractionTier: Send + Sync {
    fn name(&self) -> &'static str;
    fn authority(&self) -> Authority;

    /// Cheap, side-effect-free check: can this tier plausibly handle `tool`?
    /// Must obey §6 (execution safety). Result is cached per run.
    fn detect(&self, tool: &ResolvedTool) -> bool;

    /// Extract exactly one level: the node at `path`, its flags, its
    /// positionals, and the *names* of its direct subcommands. Do not recurse.
    fn extract_node(&self, tool: &ResolvedTool, path: &[String]) -> Result<CommandNode>;

    /// False when the source is already fully in memory (e.g. carapace), in
    /// which case the runner requests the whole tree in one call and there is
    /// nothing to defer.
    fn is_incremental(&self) -> bool { true }
}
```

The runner:

1. Renders immediately, from a stub root carrying only the tool's name.
   Resolving the name on `PATH` is a filesystem lookup with no spawn, so the
   TUI does no extraction before its first frame.
2. Queues the root for a background fill, then cascades: every completed
   fill queues the children it just discovered, walking the whole reachable
   tree on a bounded pool, cancelled on quit and capped at 4096 nodes. The
   walk is roughly breadth-first: each fill queues its children behind
   everything already waiting. The cap stops only this walk.
3. The queue has one entry point, a request for one command carrying its
   urgency (walk or user), whether to force a re-run, and a time limit. The
   walk, the cursor coming to rest, `→`/`Enter`, the verbatim view's fetch
   and `r` all send it, and the queue alone decides: a command already
   waiting is promoted and never added twice, one running is left alone and
   a forced request re-runs it once after it finishes, and one done runs
   again only when forced. A user request for a node the walk never queued
   (past the cap) takes the front, and only the latest unforced one holds
   it, so a held arrow key probes nothing on the rows it passes; a forced
   request is never displaced. One pool thread is kept for user requests, so
   the walk never occupies the thread the row under the cursor needs.
4. Each command has one probe record on the screen: not probed, queued,
   running, or done with its outcome (parsed, empty, failed, timed out) and
   the output kept for `t`. The tree's `⋯ loading` rows, the page notices and
   the verbatim view all read it, and a reload, re-extract or quit clears it.
   A re-run keeps the previous result until the new one lands. A node shows
   `⋯ loading` from the moment its probe is queued until its result is
   spliced in.

**Warming covers the whole tree, not one level ahead.**

**Background fills never expand the node they fill.**

**Pool sizing is one worker per core, clamped to `[2, 8]`.** The cost is a
slower background warm, paid in time nobody is waiting on, since the
row under the cursor still jumps the queue.

Non-incremental sources (carapace) return their full subtree at step 1.

### 5.3 Partial failure is normal

A tier that fails on one node must not invalidate the tier. The runner
records per-node, per-tier status and keeps whatever merged. `TierStatus`
is surfaced in the `?` overlay and in `mandible --doctor <tool>`, so "why is
this flag missing" is answerable without a debugger. The runner errors only
when no tier produced a root node.

**`mandible --report <TOOL>`** assembles a paste-ready bug report:
mandible's own version, the target tool's version when recoverable, the
`--doctor` diagnostic, and a raw `--help` capture, followed by the
repository's issues URL. It goes through the same sanctioned probe
chokepoint every other tier uses and adds no new argv shape. A tool's
version is scraped best-effort from the `--help` banner already captured,
but most tools never print one there, so the report usually asks the
person filing it to paste `<tool> --version` themselves rather than
issuing a new probe shape against §6 rule 2's closed list.

**`mandible --review <SEED>`** (with `--audit-dir`, default `audit`) opens
the audit review loop (§13.1c) inside the real TUI: it walks
`audit/<SEED>.toml`'s pending entries in file order, opening each tool
exactly as `mandible <tool>` would, and saves a verdict to the manifest
immediately after every confirmation, never batched, so a killed session
resumes at the next pending entry with everything answered so far intact.

### 5.4 Subcommand paths, and children the parent never documented

**`mandible <tool> <sub> [<sub>...]`** opens the tool at that node, the same
place browsing there lands: ancestors expanded, the node selected, nothing
else expanded, since expansion is user intent (§5.2). The path is an intent
held across frames, not an action taken at startup, since the tree is a
bare stub until the background root fill arrives. A path the tree turns out
not to have is reported in the status line once the parent that would hold
it is known-complete, never before, rather than refused at the command
line, since the tree beside the message is where the real name is.
`--doctor` and `--report` take a tool name alone; extra words there are
refused rather than dropped.

**A `<parent>-<sub>` executable on `PATH` is a child discovered by
convention.** `cargo --help` never lists `clippy`; `cargo-clippy` sits on
`PATH`, and `cargo clippy` works because cargo dispatches to it. git does
the same for `git-lfs`. The rule is keyed on the naming convention alone,
never on a tool's name (§1):

- **The parent's own documentation wins.** A sibling whose name the tool
  already documents is dropped, since the attested node already reaches
  the same command and a guess must not overwrite what the tool said. The
  rest are appended after the documented children.
- **A parent that documents no command at all gets none of these.**
  Dispatching on a first argument is a thing a tool says it does by listing
  at least one command of its own. `dpkg --help` lists no commands, and the
  27 `dpkg-*` programs beside it are separate tools `dpkg deb` does not
  reach; without this rule `mandible dpkg` opened on 27 rows of guesses and
  nothing else. Keyed on what the parent's own text said, never on its
  name, and it does not suppress the case this section exists for
  (`cargo`/`git` both document plenty) or make the convention reliable
  where a real list exists (`apt --help` lists commands, so `apt-get` and
  `apt-cache` are shown, marked, and are not `apt get`).
- **Root level only.** The convention is a tool dispatching on its first
  argument; nothing dispatches `cargo clippy fix` to `cargo-clippy-fix`, so
  nothing looks for one, and a discovered node's own children come from its
  binary's help in the ordinary way.
- **Name-shape checked, first `PATH` entry wins, alphabetical, capped.**
  The same command-name-shape rule every tier applies (§7 Tier B) keeps a
  versioned or capitalized helper out; a shadowed sibling is reported once,
  under the binary that would actually run; ordering is alphabetical since
  there is no document order to preserve; capped at 64 per parent so a
  `libexec` directory on `PATH` cannot hand the warmer hundreds of extra
  probes.
- **It is tree assembly, not an extraction tier.** Discovery reads the
  running machine's `PATH`. A tier that did it would make every corpus
  fixture (§13.2, frozen bytes, zero subprocesses) depend on what happens
  to be installed beside the tool, and would put a machine-local fact into
  `--doctor`'s account of what the tool said.

**Probing follows the binary, not the guess.** A discovered node's probe
target is its own binary with the path rebased onto it: `["cargo",
"clippy"]` is probed as `cargo-clippy` at `["clippy"]`, a root `--help`
byte for byte what `mandible cargo-clippy` already runs. The expand path
and the raw view (`t`) use the same redirect, so the pane shows the
document the tree was built from and names the argv that produced it.
`CommandNode::discovered_binary` carries this on the node (`None` for
everything a tier produces); merge keeps any contributor that has one,
since a merge can only add evidence, and the snapshot format omits it when
absent, so no fixture moves.

**The node is marked unverified, and stays marked.** A filename is evidence
about the filesystem and a guess about the tool: cargo really does
dispatch `cargo clippy`, and nothing dispatches `dpkg query` to
`dpkg-query`. The tree row carries an `unverified` marker and the detail
pane names the binary the guess came from, ahead of every other caveat, since
how well that binary's own help parsed says nothing about whether the
parent dispatches to it (§9.2). Showing the row is right, since the command
is usually real and otherwise unreachable from the tool the user opened;
showing it unmarked would be the same move as inventing structure.

**Why.** Recursive probing is the single largest UX risk in the project
[M-3]. A whole-tree `extract()` forecloses the only real fix, which is why
the trait is scoped to one node at a time.

Warming only one depth past what the user had expanded kept the spawn
count minimal but cost more than it saved: an unexpanded node is invisible
to search, since the index can only hold what has been extracted, and a
node that renders empty with nothing explaining that it needs a keypress
reads as a bug rather than laziness. Filling everything in the background
is the same total work spread over idle time, and it is what makes a
search over the whole tree honest. This is not a return to §5.1's eager
extraction: nothing blocks startup or a keystroke, the pool is bounded,
and what changed is not how much gets extracted but what the user waits
for, which is nothing.

Expansion is user intent. Auto-expanding on arrival, once every node is
warmed, would unfold the entire tree and bury the user in rows they never
asked for, which is why a background fill never expands the node it
fills.

An earlier pool-sizing design oversubscribed on the theory that a warming
job spawns a child and blocks on it, costing no CPU of its own. That held
for a typical small C tool and was measured false where warming is
heaviest: a `docker` invocation burns 70–100 ms of real CPU per spawn (Go
runtime startup plus a daemon round trip), so many concurrent probes on a
4-core machine pegged every core for the duration of the warm, reported by
a real user as the tool maximizing their CPU for minutes. One probe per
core keeps the machine responsive.

Non-incremental sources cost nothing to return in full, so there is no
reason to defer them.

**Implemented in.** `mandible-extract/src/runner.rs`,
`mandible-extract/src/tier.rs`, `mandible/src/discovery.rs`,
`mandible/src/app_runner.rs`, `mandible/src/doctor.rs`,
`mandible/src/report.rs`.

---
---

## 6. Execution safety policy

**Decides.** What argv shapes, environment and process handling every tier
is permitted when it runs another program.

**Rules.**

All ten rules below are enforced at the `exec::run_inert` chokepoint, the
single place every tier spawns a process through, so no tier can bypass one
by another route. A test runs the full pipeline against a shim binary that
logs its own argv and environment, and fails on any invocation outside the
allowlist below.

0. **Programs that signal processes or change machine state are invoked
   only as `<tool> --help`.** `kill`, `pkill`, `killall`, `killall5`,
   `skill`, `xkill`, `fuser`, `halt`, `poweroff`, `reboot`, `shutdown`,
   `telinit`, `init` may run with exactly that one argv. Every other shape
   is refused before anything is spawned.

   A second, narrower gate closes the general form of the same hazard for
   every tool, not just these thirteen: Tier B's `<word> --help`/`-h`
   probe (§7 Tier B) fires only when a node's `heading_attested` bit is
   true, meaning the word came from a recognized command heading or from
   a production listing the commands in a command slot (rule 2f), never
   from layout alone. A non-attested node is declined, never probed under a
   fabricated word. The root is exempt by construction, since it is the
   name the user typed. This gate and rule 0's list are deliberately
   independent: the gate governs when a word is trusted enough to become
   argv at all, the list governs what these thirteen programs may be asked
   to do even with a trusted word, since for them even a genuine,
   correctly-attested subcommand name is itself a target. A second,
   separate attestation bit, `invocation_attested`, marks a name found by
   layout evidence strong enough for the coverage harness to trust as real
   (§7 Tier B's headingless-invocation-table recognizer) without being
   heading evidence strong enough to probe — the two bits are never
   conflated, and this gate reads only `heading_attested`.

   A third, narrower bit, `abbrev_probe_attested`, admits one closed case
   (§16, docs/shapes.md S-167). It marks a node the usage-optional-
   abbreviation recognizer produced. That recognizer matches a `Usage:`
   line whose leading word carries a bracketed optional-abbreviation
   suffix, for example `lldb-server`'s `g[dbserver]`. This gate now admits
   a node when `heading_attested` is true or `abbrev_probe_attested` is
   true. No other recognizer ever sets this bit. `invocation_attested`
   never implies it; a headingless-invocation-table node still stays
   declined. Rule 0's thirteen-program list is checked first, and it wins
   unconditionally before this gate runs at all.

   A fourth bit, `help_word_attested`, admits one closed case (§16,
   docs/shapes.md S-189). It marks a node that the same help text named by
   invocation and that also prints a strict `<tool> help <COMMAND>` line.
   The line must open with the tool's own name, so a sentence such as
   "See 'git help <command>'" never matches. The bit admits exactly one
   probe, `help <word>` (rule 2c), and never `<word> --help`. The word
   `help` itself is never marked. Rule 0's thirteen-program list is checked
   first here too, since `help <word>` is never exactly `["--help"]`.

   A fifth admission is not a node bit but a probe shape, rule 2d: a root
   text's own listing sentence admits the invocations it quotes. Rule 0's
   list is checked first there as well.

1. **Never invoke a bare binary.** An argv is never empty. Running an
   arbitrary binary with no arguments is how you launch a REPL, block on
   stdin, start a daemon, or trigger a tool whose no-argument default is an
   action.

   **1a. A framework protocol's own words are a bare invocation to a tool
   that does not speak the protocol.** `__complete`, `completion <shell>`,
   and `-- <partial>` are subcommand invocations only in the framework that
   defines them; fired at an arbitrary binary they are ordinary positionals,
   and rule 1's prohibition applies in substance even though the argv is
   non-empty. A protocol word requires prior evidence that the tool speaks
   the protocol, read from the tool itself, never from its name: Tier E
   gates `__complete` on the `spf13/cobra` marker in the compiled binary,
   Tier C gates `completion <shell>` on that same marker or the tool's own
   `--help` naming the command (§7).

2. **Only inert argv shapes.** A tier may invoke a tool only as:
   `__complete <words...>`, `completion <shell>`, `--help`, `-h`,
   `help [<words...>]`, `help <option>` (rule 2d),
   `<words...> --help`/`-h` (a subcommand path's own
   probe), `<words...> --help <word>` or `<words...> -h <word>` (rule 2b), a hint the tool's own
   answer quotes (rule 2e), `<words...> help` for a command a grammar
   production listed (rule 2f), or `-- <partial>` under
   `COMPLETE=` (currently unused — no tier constructs it since Tier E's
   clap probe was removed, kept on the type only so removing it is not a
   breaking change). Any other shape needs a spec amendment.

   **2a. No empty argument the tool could read as its first positional.**
   `--` is the option terminator essentially every getopt program discards,
   so `<tool> -- ""` delivers an empty string as the tool's first
   positional, and a program whose first positional is a pattern reads that
   as *match everything*: `pkill -- ""` was measured terminating every
   process in a private PID namespace. Exactly one empty argument is
   permitted, cobra's completion word, which is protocol-required and never
   the first positional — the `__complete` sentinel always precedes it.

   **2b. `InertArgv::HelpExpand` — the truncation-confession follow-up.**
   Some tools state, in their own printed text, that `--help` is not the
   full document and name the word that gets the rest. See `docs/shapes.md`
   S-080. `word` is copied verbatim from a closed, content-keyed grammar
   matched against the tool's own output, never guessed and never keyed on
   the tool's name; the flag the tool wrote (`--help` or `-h`) always
   precedes `word` in the rendered argv, so a getopt that stops at the first
   non-option still reaches it first; and expansion is followed at most
   once, structurally, with no recursive call back into detection. When
   several fuller invocations are listed, only the most complete one is
   probed (`all`, then `full`; S-278), as written; a templated form such as
   `-h type=name` is never built. Rule 0's list still wins
   unconditionally, since `HelpExpand`'s argv is never exactly `["--help"]`.
   A confession's `word` needs no separate attestation, since it is copied
   from a probe that was itself already attested. Scope is deliberately
   narrow: only the single-word "expand to one complete document" shape is
   followed; a confession detected but not followed (an unrecognized word,
   a failed probe, or a rule 0 refusal) caps the node's status at
   `incomplete` rather than reporting a confident `ok` over a document the
   tool's own text called incomplete. Two further confession shapes are
   detected but deliberately not followed, each needing its own future rule
   2 amendment: an unquoted flag-table row and a flag-value class
   enumeration (S-080 again). Detecting without following changes only what
   gets recorded on the node, never what argv gets constructed, so neither
   needs an amendment on its own.

   **2c. `InertArgv::HelpSubcommand`, the `help <word>` probe.** The argv is
   `help <words...>`, sent only for a node whose `help_word_attested` bit is
   true. `words` is the path of a word the tool's own text named by
   invocation line, never a guessed one, and `help` is never one of them.
   The word is one argument, so the probe cannot be read as a bare
   invocation. The answer is parsed like any other node document.

   **2d. `InertArgv::HelpListing`, the listing-invocation probe.** The argv is
   `help <option>`, sent only for the root and only when the root's own text
   has a closed sentence saying the tool's own quoted `help` invocation
   lists its commands: `'<tool> help <option>' [and '<tool> help <option>']
   [to] list[s] [all] [available] subcommands|commands`, or `<summary|list|
   listing|overview> of all subcommands|commands, run|use '<tool> help
   <option>'`. The quote opens with the tool's own name, `option` is `-X`
   or `--word` and never `-h` or `--help`, and at most two invocations are
   sent, each as named. A prose mention ("See 'git help <command>'"), an
   invocation the sentence does not say lists commands ("see 'snap help
   --all'") and a third invocation never match. The answer is read like a
   command table, under the lead that it lists the tool's commands (the
   sentence says so), and the names the root lacks are appended; rows under
   a group heading that names a documentation noun (interfaces, formats,
   protocols, guides, concepts) are not subcommands and are dropped. Every
   listed row is `heading_attested`, so its own page probe is the existing
   gate. Rule 0's list still wins, since the argv is never exactly
   `["--help"]`. Docs/shapes.md S-214.

   **2e. `InertArgv::HelpHint`, the tool's own instruction for getting
   help.** Rules 2b, 2c and 2d are three instances of one rule: beyond the
   fixed probes, mandible runs a help invocation only when the tool's own
   printed text quotes it, and what may be run is fixed by a vocabulary, not
   by the phrasing. Docs/shapes.md S-256.

   1. *When.* Only when the answer gave mandible nothing: the parser found
      no flags, commands, operands or usage line in it, or it is a man page,
      or the tool said its help is incomplete and rule 2b did not expand it.
      An empty or timed-out answer has no text to quote. A page that parses
      keeps its result and never triggers this rule; 2c and 2d fire on
      usable pages, as before.
   2. *What.* A quoted invocation found in that same answer. The quote
      opens with the tool's own name as invoked, and every later word is
      one of `--help`, `-help`, `-h`, `help` (the constant `HINT_SAFE_WORDS`
      in `exec/policy.rs`, the only copy; `help` only as the first word),
      `all` directly after `--help`, a command name the same text lists in
      the forms `help <command>` or `<command> --help` (or `-help`, `-h`),
      or, for a subcommand node, the node's own path opening the argv. At least one word is a help word, so
      a quoted command alone is never run. Any other word, `-?` included,
      and the hint is not followed. The grammar matches `try "X -help"`,
      `try 'X help'`, `run "X --help all"` alike; prose such as
      "See 'git help <command>'" carries `<command>` and never matches.
   3. *How often.* At most two hints per node, none equal to an argv
      already sent, never recursive: a page a hint reached is parsed, not
      searched for more hints.
   4. *Kept only if it is help.* The new answer must pass the help-shape
      check (`looks_like_help_output`, not a man page); otherwise it is
      discarded and the first answer stands. The worst case is one wasted
      probe.
   5. *Rule 0 wins.* A listed program is never sent anything but
      `--help`: `run_inert` refuses a hint like every other argv that is
      not exactly `["--help"]`, before spawning.

   A new phrasing of a hint is a grammar line plus a corpus fixture and a
   sweep-diff, like any parser shape. A new word in `HINT_SAFE_WORDS` changes
   what mandible may run and is a maintainer decision (§16).

   **2f. `InertArgv::HelpAfterCommand`, `<command> help` for a command a
   grammar production listed.** iproute2 writes `ip [ OPTIONS ] OBJECT {
   COMMAND | help }` and `where OBJECT := { address | link | ... }`; each
   object prints its page as `ip <object> help`. Rule 2e's filter forbids
   `help` after a command word on purpose (`tool delete help` could act), so
   this is its own rule, and 2e's filter is unchanged. Docs/shapes.md S-258.

   1. *Which nodes.* Only a node the production reader made (§7 Tier B,
      S-258): a usage form puts `NAME` in its command position and a
      `NAME := { a | b }` production lists the words. The node carries
      `help_slot_attested` only when that same usage form shows `help` as an
      alternative in the slot right after the placeholder (`OBJECT {
      COMMAND | help }`, `OBJECT [help]`). A production without it, a `help`
      elsewhere in the usage, and every other node get no such probe.
   2. *When.* Only when the normal `<command> --help` answer gave the parser
      nothing, by the same test as rule 2e (nothing parsed, a man page, or an
      unexpanded confession). The probe is sent before 2e's quoted hints,
      and an identical quoted argv is not sent twice.
   3. *How often.* At most one per node; never recursive; the root has no
      command word and is never asked.
   4. *Kept only if it is help.* Help-shape validation, not a man page;
      otherwise the first answer stands.
   5. *Rule 0 wins.* A listed program is never sent anything but `--help`;
      `run_inert` refuses this argv before spawning. The type has one
      constructor, `InertArgv::help_after_command`, which returns `None`
      unless the evidence bit is set and the path is non-empty command words
      (no flag, not `help`).

   The production's words are probed with `<command> --help` like any
   listed command, so the reader sets `heading_attested` on them: a
   production in a command slot is the tool's own list of its commands.

3. **stdin is always `/dev/null`.** No tier may ever inherit or pipe stdin.

4. **Hard wall-clock cap**, 2 s for `detect`, 30 s for `extract_node`. On
   expiry, kill the process group, not just the child, since a completion
   script can spawn helpers a direct-child kill would leak.

   A help probe that hits the cap is a timed-out page. Its partial output is
   never read, and the page is never answered from another probe's text:
   `git filter-branch --help` prints a man page at once and `-h` sleeps 10 s
   by the tool's own design, so a cap shorter than the sleep made the page
   the parsed `-h` text on one launch and the man page on the next. The cap is
   the total for one read of one command, every help form together: each later
   form gets what is left, and once nothing is left no further form is
   started and the read is recorded as timed out. `r` reads
   a command whose last read timed out under a 2-minute cap, also in total. `--doctor` and
   `--report` take `--no-timeout` to let every probe run as long as it needs,
   and without it report the timeout as a failure. The coverage sweep and the
   audit read through `RecordingProbe` (`xtask/src/misattribution.rs`), which
   caps every probe at 10 s, so their recorded results do not move with the
   app's cap. A scope (`mandible_extract::exec::with_extract_limit`) sets the
   limit for each read inside it, and tiers run their probes through
   `exec::run_probe`, which hands each probe what is left of the read's limit.
   Outside a scope each probe has the default cap to itself.

   The process group is not sufficient on its own: a program that
   daemonises (`fork`, parent exits, child `setsid`s) leaves the group and
   the session, after which nothing about the survivor points back at the
   probe. This is not a hang — every probe that leaked one still returned
   normally within its own timeout — so no timeout change could have
   caught it. [M-24] has the measured count and the tools involved.

   `run_inert` reaps before returning. The process marks itself a child
   subreaper (`prctl(PR_SET_CHILD_SUBREAPER)`), so an orphaned descendant is
   reparented to mandible regardless of how many times it forked or
   `setsid`ed. A per-invocation token in the probe's environment,
   cross-checked against `/proc/<pid>/environ`, attributes a survivor to
   *this* probe, since adoption alone cannot distinguish a leaked daemon
   from a concurrent probe's legitimate child. Killing is by pid, never by
   process group, since an escapee's pgid is usually its already-recycled
   direct-child pid. Linux only; elsewhere the leak stands as the residual
   risk rule 8 documents. This is containment for a probe that should never
   have been sent, never a reason to send a riskier one — the fix is rule
   1a and §7 Tier C's evidence gate.

   The reap runs inside `run_inert`, so it cannot run when mandible itself
   exits or is killed while a probe is in flight. On Linux the probe's
   direct child also sets `PR_SET_PDEATHSIG` to SIGKILL between `fork` and
   `exec`, so the kernel kills it with its parent. A descendant that has
   already left the child's session is not covered by this and is still
   left to the reap. On other systems a probe in flight when mandible dies
   keeps running.

5. **Bounded output.** Read at most 8 MiB of stdout+stderr per invocation,
   since a tool that streams forever must not exhaust memory. Reader
   threads or a poll loop are mandatory to avoid pipe deadlock on large
   output.

6. **Sanitized environment, and a new session.** Clear `LESS`; set (not
   merely clear) `PAGER`, `MANPAGER`, `GIT_PAGER`, `SYSTEMD_PAGER` to `cat`,
   since several ecosystems read an *unset* pager variable as "go find one
   yourself"; set `BROWSER=true`, a no-op program, so a `help <word>` probe
   cannot open a browser; set `TERM=dumb`, `NO_COLOR=1`, `COLUMNS=100`,
   `LC_ALL=C.UTF-8`. Spawn the probe as the leader of a brand-new session,
   not merely a new process group: `process_group(0)` alone leaves the
   child in mandible's own session, so its controlling terminal stays
   reachable, and a descendant can `open("/dev/tty")` directly regardless
   of what its own stdio was redirected to. [M-17] measured the mechanism
   directly with a shim that only attempts that open: under
   `process_group(0)` alone it succeeds; spawning the probe in its own
   session (`pre_exec` + `setsid()`, this crate's one audited `unsafe`)
   makes the same call fail with `ENXIO`. The pager variables stay set to
   `cat` regardless, as defense in depth against a pager gate weaker than
   the one [M-17] measured.

7. **Never write.** No tier may pass an argument that could name a file the
   tool would create or modify.

8. **Redirect every writable location a probe might reach.** Rule 7 is not
   sufficient, since some tools write unprompted on `--help` — [M-11] found
   a coverage run causing font-cache writes and a `mysql_secure_installation`
   config with an empty root password. Every probe runs with `CWD`, `HOME`,
   `TMPDIR`, `XDG_*`, and `XDG_RUNTIME_DIR` pointed at a per-invocation
   scratch directory, deleted afterward, one subdirectory per variable
   rather than one shared directory (a shared directory is a filesystem
   shape no real machine has, and let a tool see one file under two
   different variables). The redirect is all-or-nothing: if the scratch
   directory cannot be built, the probe is refused with a named error,
   never run against the inherited environment.

   The scratch directory holds no project, so a command that needs one answers
   with its own error (`pnpm start --help`: `[ERR_PNPM_NO_IMPORTER_MANIFEST_FOUND]
   No package.json ... was found`). A subcommand answer of one or two lines whose
   first is led by an error marker (`[ERR_...]`, `error:`, `Error:`, `fatal:`),
   with no usage or option row, is the tool failing, not help: the node has no
   page of its own, the same as an answer refusing the word as a command. The `t`
   view still shows what the tool printed.

   The scratch root is always `$HOME/.cache/mandible`, on every OS, with one
   `mnd-` directory per probe inside it. The root is mode 0700 and owned by
   the current user: a pre-existing root is opened without following a
   symlink and tightened to 0700; a root that is a symlink, not a directory,
   or owned by another user refuses the probe with the same named error, with
   no fallback location. The interactive binary makes the root before it
   opens a tool and, when it cannot, exits with that error named. Neither `TMPDIR` nor
   `XDG_CACHE_HOME` is consulted, since either may name a shared directory.
   The reason is upward search: a tool run from the scratch directory may
   look in every parent for project files (`pnpm start --help` runs the
   `start` script of the nearest `package.json`). Under `/tmp`, any local
   user could plant that file; under the home directory, only the user and
   root can write above the probe. A crash leaves its directory behind, so
   the first probe of a run removes `mnd-` directories older than one hour
   from that root, without following symlinks. Residual: a tool that walks
   up still reaches the user's own files above `~/.cache`, such as
   `~/package.json` or a dotfiles repository at `~/.git`. This is a known
   limit.

   Full containment needs OS-level sandboxing; until then this is a
   documented limit, not a closed one. The timeout kills the probe's
   process group, which a `setsid`ing child leaves, so anything that
   daemonises can survive it — a CI sweep measured this directly, naming
   the tools that started and never finished (a browser-driver server, an
   editor, a REPL, a kernel-probe attacher). The common property is not the
   tool but the behavior: `--help` is not what these programs do when they
   do not recognize it, and what they do instead outlives the process
   group mandible can reach. Exposure differs sharply by use: interactive
   use probes one tool and its subcommands, while the coverage harness runs
   thousands of arbitrary binaries in one process and is the only place
   orphans accumulate.

   One deliberate exception: toolchain-resolution variables
   (`RUSTUP_HOME`, `CARGO_HOME`, `PYENV_ROOT`, `NVM_DIR`, `RBENV_ROOT`,
   `ASDF_DIR`, `SDKMAN_DIR`, `VOLTA_HOME`) pass through, since redirecting
   `HOME` breaks every version-manager shim that resolves the program it
   stands in for through it. `HOME` itself stays redirected. This is a
   closed list of ecosystems, not of tools, which keeps it on the right
   side of §1: the knowledge is how version managers locate toolchains, not
   how any one tool works. Where a manager falls back to a documented path
   under the real `$HOME` when its own variable is unset, that default is
   materialized from the real home before the redirect, since almost nobody
   sets these variables by hand.

9. **Mask the redirect back out of the output.** A tool printing a
   `$HOME`-derived default prints the sandbox's, not the reader's — measured
   producing `docker --help` output naming a scratch directory deleted
   moments later, with nothing marking it as anything but docker's own
   documentation. Each scratch path is replaced with the variable that
   stood in for it, at the same boundary the redirect applied, never with
   the reader's real home directory, which the tool never actually stated.
   Every path is registered under both its logical and its canonicalized
   spelling, since a probe that resolves its own working directory prints
   the physical one and a symlinked `TMPDIR` would otherwise leave a
   mangled hybrid path on screen. Matching is on this invocation's exact
   path, never a pattern, so a temp path a tool legitimately prints is
   untouched. Residual: a path a tool wraps across two lines at the
   `COLUMNS` this policy sets cannot be matched. The scratch path is longer
   than a temp path (`$HOME/.cache/mandible/mnd-XXXXXX/<subdir>`), so the
   prefix is kept short, and the masked form (`$HOME`, `$PWD`) is what the
   reader sees whenever the path stays on one line.

10. **Refuse to start at all under uid 0.** The binary checks its effective
    uid before the TUI, `--doctor`, or `--report` resolves a tool, and
    before any probe spawns. Refusal names the flag that lifts it,
    `--allow-root`.

    A subcommand probe such as `fail2ban-client start --help` reaches a
    daemon socket, and under root that is an action rather than a question.
    mandible never asks for or gains privileges itself, so this rule is
    about the privilege the user already brought, not one mandible seeks.

**A convention-discovered node (§5.4's `<parent>-<sub>` children, named by a
file on `PATH`) adds no argv shape and no exemption.** It is probed as its
own binary's root `--help`, never as a subcommand word, so it needs no
attestation, exactly as the root the user typed does not. Every rule above
still applies to that binary on its own terms — rule 0 matches the file
name it was discovered under, rule 8's redirect and rule 4's reap are the
same probe machinery. Discovery itself spawns nothing; it is a directory
read.

**Why.** mandible runs other people's binaries. This is the part of the
design that can damage a user's machine, and it gets its own section and
its own tests.

Rule 0 began as a total ban after `mandible pkill` froze a machine badly
enough to need a reset. The mechanism was rule 2a's empty argument, not
argument permutation as first assumed — measured directly: `pkill --help`,
`pkill victim --help`, `killall victim --help` all killed nothing on this
box. What the ban was actually protecting against, never written down
until it was measured: `-h` is not a help flag on these tools. `halt -h`,
`poweroff -h`, `reboot -h`, `shutdown -h` each attempt the real operation,
and mandible falls back to `-h` whenever `--help` fails [M-17] and [M-18].
`--help` itself is safe and yields real flag lists for all thirteen, so
the rule keeps what is measured harmless and refuses what is measured
dangerous.

Rule 0 is a safety rule about what may be executed, closed and short, and
is deliberately not the per-tool knowledge §1 forbids: §1 governs
extraction, where a per-tool list would grow without bound. Every entry in
rule 0 shares one fact about the program itself, that it signals processes
or changes machine state, independent of its output format.

Rule 1a exists because `wall __complete` broadcast that word to every
logged-in terminal on a reporter's machine, since `wall` treats an
unrecognized first positional as the message to send, and `completion
zsh`/`bash` sent speculatively left hundreds of daemons running (rule 4).
Neither was a bad shape; both were a right shape sent to the wrong
program. A per-tool list of who may be probed would be §1's forbidden
knowledge wearing a safety label, so rule 1a requires evidence instead.

**Implemented in.** `mandible-extract/src/exec/`. Rule 10 is implemented in
`mandible/src/root_guard.rs`, ahead of the exec chokepoint, since it governs
whether mandible starts at all rather than one probe's argv.

---
---

## 7. Extraction tiers, in detail

Tiers are listed in the order they are attempted, which is a cost ordering,
cheapest first. Conflict resolution is by `Authority` (§4.4), never by
attempt order. Conflating the two was revision 1's central error.

### Tier A — REMOVED (was: vendored spec catalog)

**Decides.** Why this tier no longer exists, and that its number stays
retired rather than reused.

**Rules.**

1. No per-tool catalog returns, here or anywhere else in the pipeline.
   Parsing is by framework (Tier A′, Tier B), never by tool.

**Why.** Revision 2 ranked a vendored 739-tool carapace-spec snapshot first.
Revision 3 deleted it, along with the vendoring script, the 11 MB payload,
and the third-party data attribution it carried. A per-tool catalog is
per-tool knowledge, the thing §1 forbids, merely relocated from code into
data belonging to someone else. It also could not stay current: a snapshot
is a point-in-time copy, and the tool on a user's machine is not. [M-12] has
the coverage numbers it bought against what it cost.

### Tier A′ — framework identification

**Decides.** How mandible identifies which framework generated a tool's
help text, before any parsing happens.

**Rules.**

1. Per-framework knowledge is bounded at 18 entries in
   `mandible-extract/src/help_text/profile.rs`. No per-tool entry is ever
   added.
2. Identification proceeds in this order, most reliable first:
   1. From the artifact. For a compiled binary, scan embedded strings. For
      a script, read the shebang plus the import line. This is ground
      truth, not inference.
   2. From the help-text signature: distinctive marker strings such as
      argparse's `show this help message and exit`, click's `Show this
      message and exit.`, cobra's `Available Commands:`, and GNU argp's
      `Mandatory arguments to long options`. Weaker, and must never be the
      only method.
   3. Unidentified: fall through to the generic layout parser, Tier B.
3. Widening a fingerprint is worth doing only alongside a grammar that
   earns it, never to move the detection number on its own.
4. Detection rate is not a target; coverage is. `--doctor` reports the
   detected framework.

**Why.** Help text is generated by a small closed set of generators, so a
grammar fix for argparse improves every Python CLI ever written, while a
catalog entry improved exactly one tool until it went stale. Step 1 is
ground truth: a Go binary linking `spf13/cobra` says so directly in its own
bytes, independent of which headings that cobra version's `--help` happens
to render [M-13]. Step 2 is weaker: it missed `docker` entirely, because
docker prints `Common Commands:` rather than cobra's own default [M-13].
That gap is why step 1 leads. Narrow, high-confidence markers identify a
minority of a real machine's tools rather than the majority a looser
fingerprint could reach [M-12]. A wrong framework silently applies the
wrong grammar with no way to signal it did; an unidentified tool falls back
to the general engine and is honestly marked low-confidence. A metric
improved by the thing it exists to detect is the same failure §13.1 warns
about, one tier up. `--doctor` turns "mandible is wrong about tool X" into
"the argparse grammar mishandles Y", a general, fixable bug report instead
of a per-tool complaint.

**Implemented in.** `mandible-extract/src/help_text/profile.rs`

### Tier B — `--help` parsing, per framework

**Decides.** How `--help` output, the one source every tool has, is parsed
into structured entities.

**Rules.**

1. One shared engine parses every framework. A single `winnow`-based layout
   parser (`mandible-extract/src/help_text/sections/`) reads section
   headings, column-aligned tables, usage synopses, and continuation
   folding by shape alone.
2. A `FrameworkProfile` (`mandible-extract/src/help_text/profile.rs`)
   supplies only vocabulary: extra heading words a framework's own
   templates use for a command block, whether the framework has a
   subcommand concept, and which heading introduces a positional-argument
   block. It carries no grammar of its own; the shared engine already
   handles `--opt=VALUE` / `--opt VALUE` / `--opt <value>` / `--opt[=VALUE]`
   and indent-relative continuation folding uniformly across every
   framework tested.
3. Two profile fields are gates rather than vocabulary,
   `argparse_subparser_quirk` and `comma_separated_command_list`. Each
   admits one framework to a dedicated scan for a shape the shared engine
   cannot express at all: argparse's `{choice,choice}` pseudo-entry and
   busybox's comma-separated applet run. A gate is still not a grammar, and
   it never loosens a rule the other frameworks rely on.
4. Adding a framework is one `match` arm in `profile()` plus one
   fingerprint in Tier A′, nothing more. If a framework's shape genuinely
   cannot be expressed by the shared engine, the fix widens the engine,
   which improves every framework at once, never adds a per-framework knob
   only one arm sets.
5. Degradation is staged, and never fabricates:
   1. Framework identified: the shared engine with that framework's
      profile, high confidence.
   2. Unidentified: the same engine with the generic heading vocabulary
      only, marked low-confidence.
   3. The parse yields nothing structurally plausible: render the raw help
      text verbatim, labelled `unparsed`, framework shown as unknown.
   4. **`same-as-ancestor`** (§16's ruling): this node's own
      selected help fingerprinted as byte-identical to a strict ancestor's
      (spec [M-19]'s self-similar-fan-out guard). Distinct from step 3 and
      not a further degradation of it: the node is not fabricating and is
      not giving up on structure it never had — it is reporting a true fact
      about the document, which the parent's own row already partially
      described (its `summary`, and its `accepted_modifiers` when the row
      carried a bracketed suffix). No information is lost by not repeating
      text one level up in the same tree, and `t` still fetches this node's
      own live text on demand, so the rule does not reduce what a reader
      can reach (AGENTS.md §3.9). `CommandNode::same_as_ancestor` records
      it; the detail pane shows the summary, a fixed notice, and the
      accepted-modifier block, never `unparsed`.
6. A command block requires a recognized heading. Layout alone is never
   sufficient evidence that a block of text names subcommands.
   `Commands:`/`Subcommands:`/`Available Commands:`/`SUBCOMMANDS`, a
   git-style group heading, and headings mentioning "operation(s)" all
   qualify; a bare word list under no heading does not.
7. A candidate name must match `^[a-z][a-z0-9_.-]*$` with no whitespace,
   and every emitted name must occur literally in the tool's own raw text
   (the existence oracle, §13.1). One narrow reconstruction is permitted
   (§16). A subcommand name may also satisfy this rule when it is a raw
   token with its bracket characters deleted and nothing else changed. No
   character may be added, removed beyond the brackets, reordered, or
   changed in case. `g[dbserver]` yields `gdbserver` this way and no other
   token yields it. This is the only reconstruction rule 7 permits for a
   subcommand name.
8. Two evidence classes short of a heading are tracked separately.
   `invocation_attested` marks a row that repeats the tool's own name, or a
   table whose row shape is unambiguous even without a heading.
   `heading_attested` marks an explicit heading. The distinction governs
   which nodes are eligible for further probing (§6 rule 0).
9. A block yielding names that fail the shape test, or a node with no
   flags, no children, and no summary, drops confidence and marks the tool
   `suspicious` in the coverage scoreboard (§13.1) rather than inflating
   it.
10. An indented list nested under a flag is that flag's `choices`, never
    subcommands. A per-value description, when the source documents one,
    stays on the value it describes rather than being dropped.
11. Each stream, stdout and stderr, is judged independently by a help-shape
    check, never by "stdout if non-empty":

    | stdout empty? | stderr empty? | picks |
    |---|---|---|
    | yes | yes | stdout (nothing to pick) |
    | yes | no | stderr, the only stream available |
    | no | yes | stdout, the only stream available |
    | no | no, stdout help-shaped | stdout, regardless of stderr |
    | no | no, stdout not help-shaped, stderr help-shaped | stderr |
    | no | no, neither help-shaped | stdout, the default |

12. Ties break toward stdout. The two streams are never concatenated for
    the parser. The raw pane (key `t`) always shows both streams, labelled,
    independent of which one the parser chose (§4.1).
13. Section headings are preserved as `Flag::group`. A heading is
    recognized by relative indentation, since real headings sit at no
    fixed column. A usage stanza can be labelled by its own preceding
    description sentence rather than by its own head line (S-012).
14. A confidence score is attached, derived from how much of the output
    the grammar actually consumed, and surfaced in the UI.
15. Recursion is lazy, per node, under §5.2: `<tool> <sub> --help` runs
    only when that node is expanded.
16. Modifiers (a letter glued to an operation letter, `ar rv`), the argfile
    sigil (`@<file>`), and environment variables documented under an
    explicit heading are recognized by shape and become their own
    `EntityKind` (§4.5), rendered in their own panel section (§9.3). None
    is inferred from prose that merely mentions the word: an ALL_CAPS word
    in a usage placeholder is not an environment variable, and a heading
    that only mentions "operation" without one-word invocation verbs
    beneath it is not a modifier table.
17. A usage synopsis's nested optional positionals, written `[A [B]]`,
    flatten to an ordered list of optional positionals. Position carries
    the dependency (`B` only makes sense once `A` is given), so the
    nesting itself adds nothing a flat, ordered list does not already say.
18. Every recognizer above is admitted only after being checked against the
    full frozen `PATH` capture set, never assumed from one tool alone
    (§13.1e).

Shapes cited in this tier: S-011 (hanging-indent prose misread as a
heading), S-012 (usage stanza labelled by its own description sentence),
S-013 (never invent subcommands from wrapped description lines), S-014
(bare-word choices block), S-015 (described choice values in a scope-flag
sub-table), S-016 (headingless invocation table naming the tool), S-017
(headed command table with a non-standard separator), S-018 (heading
sharing a line with its first row), S-019 (pseudo-heading rewind inside a
sticky chain), S-020 (modifier table), S-021 (argfile row), S-022 (an
"operations" heading), S-023 (environment section), S-029 and S-091 (banner
text fabricating a flag when streams are merged), S-092 (a settings table
misread as subcommands), S-094 (a non-command "help topics" heading that
breaks a sticky chain).

**Why.** `--help` is the only source every tool has, everywhere, and it is
always current because it comes from the installed binary. A grammar fix in
the shared engine improves every framework at once. Rendering unparsed text
verbatim (rule 5.3) is honest, not a failure: a tool that conforms to no
convention is displaying its help the way its author intended. The
alternative was shipped once and fixed: it invented 39 phantom subcommands
for `tar` out of wrapped description lines [M-10]. `openssl --help` writes
0 bytes to stdout and 2,908 to stderr; `ip --help` exits 255 with output
only on stderr, so exit code and non-emptiness cannot decide which stream
to parse [M-8]. Merging a diagnostic preamble into the document is how
banner text becomes a fabricated flag (S-091, S-029), so the two streams
are judged separately and never concatenated. Revision 1 parsed only the
root; subcommand flags need a probe per node, which is why recursion
exists. The atlas (`docs/shapes.md`) records what was found and what fired
on it. This section states the rule each recognizer enforces, not its
history.

**Implemented in.** `mandible-extract/src/help_text/sections/`,
`mandible-extract/src/help_text/profile.rs`

### Tier D — man page enrichment

**Decides.** Whether and how man pages fill gaps `--help` parsing leaves.

**Rules.**

1. Two sub-cases apply. `mdoc(7)` pages use semantic macros (`.Fl` for a
   flag, `.Ar` for an argument), so the AST genuinely distinguishes a flag
   from prose. `man(7)` pages are typeset prose with weak semantic tagging:
   section boundaries extract reliably, but individual flag/description
   pairs need the same heuristics as Tier B.
2. Never regex the rendered output of `man <tool>`, and never parse
   `mandoc -T tree`.
3. Implementation is a pure-Rust subset parser, never `libmandoc` FFI. The
   parser targets man(7) `.TP`/`.IP` + `.B`, with `.It Fl` for mdoc.
4. It gates on the tag line beginning with a flag, never on an `OPTIONS`
   section heading, since several real tools document options under
   `DESCRIPTION` instead [M-14].
5. Multi-page discovery, for the tools this tier does help, walks
   `<tool>-<sub>.N` siblings via `MANPATH` and `man -k`.
6. Trigger: zero-confidence fallback only, off by default. This tier fires
   only where the help-text tiers produced nothing usable. It never
   enriches a parse that already succeeded, and shipping it at all is
   opt-in. §16 records the ruling and why.
7. Where it does fire, per-field provenance labels the prose `man`, so a
   reader can see a description came from a page rather than from the
   binary.

**Why.** The OpenBSD manual documents `mandoc -T tree`'s format as unstable
and says not to write parsers against it, and there is no `-T json`.
`libmandoc` is not a shipped library on Linux [M-6], so using it would mean
vendoring and building mandoc's C source, and `#![forbid(unsafe_code)]`
rules out the FFI regardless. Most relevant pages are man, not mdoc [M-14].
Man pages are generated too, the same insight as Tier A′ one tier down:
help2man, asciidoc/docbook-to-man, mdoc, and hand-written roff partition
this space the way clap/cobra/argparse partition help text. The first step
is a generator survey with a go/no-go per generator, not a parser. git's
own 184 `git-*.1` pages are asciidoc-generated and contain zero `.TP`
macros, so a `.TP`-targeting parser recovers nothing from git regardless of
how well it is built [M-16]. git's flags are reachable far more cheaply
through `-h` (§7 Tier B, [M-16]).

**Implemented in.** `mandible-extract/src/manpage/mod.rs`

### Tier C — completion script structural parsing

**Decides.** Whether shell completion scripts can be parsed for structure,
and when that is safe to attempt.

**Rules.**

1. For a tool that supports `<tool> completion bash|zsh|fish` (clap, cobra,
   click, oclif, and many hand-rolled CLIs): generate the script, then
   parse it with a real shell grammar, never regex.
2. Parsing never executes the script.
3. Crate: `brush-parser`.
4. zsh is parsed before bash. zsh's `_arguments` blocks carry a spelling
   and a description in one structure. Walk `complete -F`/`compgen -W`
   registrations and `case "$prev" in` branches as typed AST nodes.
5. Gated on prior evidence that the subcommand exists, never sent
   speculatively. `CompletionScriptTier` constructs the `completion
   <shell>` argv only when Tier A′'s artifact scan already found the
   `spf13/cobra` marker, or when the tool's own root `--help` names
   `completion`/`completions` as the first token of a command-table row.

**Why.** `completion <shell>` is a framework protocol's own words, and
sending it to a program that does not speak the protocol is a bare
invocation under §6 rule 1a. Revision 1 selected `conch-parser`; it is
unmaintained and a future Rust version rejects it at build time [M-9].
`yash-syntax` is avoided as GPLv3, which would oblige the whole binary
under GPL if statically linked. Bash completion functions carry only
spellings and typically compute candidates at runtime, so static parsing
recovers far less from bash than from zsh. A cobra binary registers
`completion` itself, whether or not the author mentions it, and it may be
hidden, so the artifact scan is one valid gate on its own. Naming
`completion`/`completions` in `--help` adds no new probe, since `--help` is
already sent to every tool. [M-23] has the cost this gate removed and the
honest limit that remains: a tool with a real, hidden `completion`
subcommand that is not cobra loses this tier.

**Implemented in.** `mandible-extract/src/completion_script/mod.rs`

### Tier E — native, self-describing binaries

**Decides.** How mandible reads structure directly from a cobra binary's
own completion machinery, and why no other framework gets this tier.

**Rules.**

1. Gated on prior evidence, never speculative. This tier only constructs a
   `__complete` argv for a tool whose own compiled bytes already identify
   it as cobra, via Tier A′.
2. cobra `__complete` requires two probes per node: flags need
   `__complete <path> "-"` [M-2], not only the empty-word probe.
3. The trailing `:N` directive line is parsed and discarded; candidate
   lines are `value\tdescription`, a `=` suffix marking a value-taking
   flag.
4. `__complete <path> ""` does not return subcommands only: cobra appends
   the command's own `ValidArgsFunction` output, which is application code
   reading live state, so a leaf's response is entirely argument data
   [M-2].
5. A candidate list becomes subcommands only when every candidate in it
   carries a non-empty description, since that is the only distinction
   cobra's own wire format offers between a subcommand row and a
   `ValidArgsFunction` row [M-2a].
6. A depth cap (default 6) and a visited set keyed by the candidate list's
   hash stop a tool that echoes root completions for unrecognized paths
   from recursing forever.
7. The `Alias for "..."` convention, and a child whose candidate set equals
   a sibling's, are detected and recorded in `CommandNode::aliases`
   instead of being recursed into, which would otherwise duplicate a whole
   subtree.
8. clap `CompleteEnv` (`COMPLETE=<shell> <tool> -- <partial>`) was probed
   once and removed. Re-adding it needs confirmation of the protocol
   before trusting a response, and a spelling that never passes an empty
   first positional.
9. argcomplete (Python) uses the `_ARGCOMPLETE` env-var convention. Same
   shape, lowest priority in this tier.

**Why.** Tier E is attempted last: it is the only tier that spawns a
process per node, but it wins structural conflicts (§4.4) because it
reflects the version actually installed. Probing every tool on `PATH` to
find out who would answer was the previous design. Probing `wall` that way
broadcast the literal text `__complete` to every logged-in terminal on the
reporter's machine, because `wall` treats an unrecognized first positional
as the message to send. That is the same shape as `pkill -- ""` under §6
rule 2a: an argv that is inert for nearly every tool and an action for one
family. [M-23] has the fleet-wide measurement showing the gate costs
nothing extraction can see. clap's `CompleteEnv` could not be spelled
safely: an empty partial sent `--` as the tool's first positional, which
`pkill -- ""` demonstrated terminating every process in a PID namespace (§6
rule 2a). Spelled `<tool> --` instead it is harmless but wrong, since `--`
is a no-op for most tools and their ordinary output then gets misread as
candidates. Unlike cobra's self-identifying `:N` trailer, detection was
only ever a shape heuristic, and on a full sweep it matched ten tools, none
of them clap [M-4].

**Implemented in.** `mandible-extract/src/native/mod.rs`

### Tier F — user override

**Decides.** Where a user fixes a tool mandible gets wrong, without that
fix ever entering this repository.

**Rules.**

1. `~/.config/mandible/overrides/<tool>.toml`, merged with `Authority {
   255, 255 }`.
2. Overrides are user-local and never vendored into this repository.

**Why.** This exists so the rare bad case has a clean exit. The pipeline
never depends on one existing. This rule is what actually enforces the §1
invariant: without it, the first hard tool gets an override committed to
git and the per-tool patch pile begins.

**Implemented in.** `mandible-extract/src/overrides/mod.rs`

---

## 8. Crate & workspace architecture

**Decides.** Which crate owns which stage of the pipeline, and which single
module may spawn a process.

**Rules.**

1. The workspace is laid out as follows:

```
mandible/                          (workspace root)
├── mandible-core/                 # IR, Text sanitization, Provenance, Authority, merge, NodeRef
├── mandible-extract/              # the tiered pipeline + runner
│   ├── framework/               # Tier A′: which framework generated the text
│   ├── help_text/               # Tier B: winnow grammar
│   ├── completion_script/       # Tier C: brush-parser AST walking
│   ├── manpage/                 # Tier D: pure-Rust roff subset [feature = "manpage"]
│   ├── native/                  # Tier E: cobra `__complete` probes
│   ├── overrides/               # Tier F
│   └── exec/                    # §6 policy: the ONLY place std::process is used
├── mandible-search/               # search index over commands AND flags
├── mandible-tui/                  # ratatui UI: tree, detail, search, overlay
├── mandible/                      # the `mandible` binary
└── xtask/                       # the measuring instruments (docs/instruments.md)
```

2. `mandible-extract/src/exec/` is the only module permitted to use
   `std::process`. A `#![deny]`-style test greps the workspace for
   `Command::new` outside that module and fails the build otherwise.
3. Per-tier modules sit behind feature flags. Default features:
   `help-text`, `completion-script`, `native`. Optional: `manpage`.

**Why.** Centralizing `std::process` in one module is what makes §6
auditable rather than aspirational. Gating Tier D behind a feature means it
is not a hard requirement for a Windows user who wants Tiers A/B/C/E, since
it only makes sense where man pages exist and is off by default in any case
(§7 Tier D). The original reason for gating it, a C toolchain for
`libmandoc`, no longer applies, since §7 Tier D is a pure-Rust subset
parser; the flag stays for users who still want to opt it out.

**Implemented in.** `mandible-extract/src/exec/`.

---

## 9. TUI design

**Decides.** The rendering framework, the layering rule between sanitized
text and widgets, and the general rendering rules that apply across every
pane.

**Rules.**

1. `ratatui` with the `crossterm` backend. Mouse support comes free, so
   click-to-expand is a real affordance, not a keyboard-only one.
2. Widgets are permitted to assume text is clean. All sanitization happens
   at the IR boundary (§4.1); this is a hard layering rule.
3. The tree row builder truncates to the pane's inner width using display
   width (`unicode-width`), not byte or `char` count.
4. Tree rows are built at fixed column offsets:
   `[indent 2·depth][chevron 1][space][name][space][summary dim]`.
5. The flattened row list is cached and invalidated on expand/collapse,
   search change, or lazy fill, never rebuilt per keypress.
6. The detail pane groups flags by `Flag::group`, with inherited flags in a
   final dimmed "Inherited" group. A deprecated flag always renders, tagged
   with its reason (§9.2). There is no hidden-flag concept: nothing but a
   removed user-override field ever set one, so the toggle that showed it
   was removed with it.
7. Scroll state is per-pane; the wheel scrolls the pane under the cursor.
8. The parsed view and the raw view each keep their own scroll position,
   vertical and horizontal. `t` restores the exact position the view being
   entered was last left at. Movement in one never moves the other, and
   nothing is mapped or scaled between them. An unscrolled node opens at
   top-left; a remembered position clamps to the extent the view has when
   restored; changing the selected node clears both views' memory.
9. Wrapping is a per-view choice, made with `w`. Wrapping on, every line
   of the page is re-flowed to the pane; wrapping off, nothing wraps, each
   line is one row, and `h`/`l`/`←`/`→` scroll 8 columns a press, clamped
   to the widest line, with a `◀`/`▶` marker, per line, in the gutter beside
   exactly the lines cut at that edge. Both views start from
   `[ui] horizontal_scroll` (§9.5), default `false`, meaning wrapped. The raw
   `--help` view (`t`) and the `unparsed` fallback are the tool author's own
   layout and share one wrap state; the parsed view has its own.
   Toggling returns the view to column 0. A wrapped USAGE synopsis
   hangs its later rows four columns right of its first row; the parser
   already joins a usage that wrapped over several physical lines into one
   logical line, so it is mandible's own reconstruction (§16).
10. A raw or `unparsed` view that is wrapping (`horizontal_scroll = false`,
    the default, or `w` pressed) never clips. A preformatted line wider than
    the pane continues onto the next row instead of ending at the border,
    without being reflowed: a fitting line arrives byte for byte, a row
    keeps its internal spacing, the cut prefers a whitespace boundary and
    falls back to a character boundary only when a token has none, and a
    continuation row carries the line's own leading indent.
11. Empty and degraded states are designed, not incidental. A node whose
    children are still being extracted shows a subtle spinner row; a tool
    where only Tier B fired shows the confidence in the footer; a tool no
    tier resolved shows the per-tier status list with a suggestion to try
    `--doctor`.
12. The parsed detail page is built once and reused. The page cache holds
    the built lines for the selected node and is in memory for one run only;
    nothing is written to disk. It is reused while the page key is equal:
    the selected path, the tree version, the pane width, whether the view
    wraps, the pane height, the palette, the glyph set, whether the description
    previews, and the search-selected flag. The tree version moves on every
    write to the tree, because the tree can only be written through
    `TreeStore`, whose write access takes a new version from a process-wide
    counter, so no two trees or writes share one. Debug builds also rebuild
    the page on every cache hit and panic if it differs from the cached one.

**Why.** Untrusted text containing newlines, tabs, ANSI, or
backspace-overstrike reaching a `Span` caused border corruption while
scrolling in a prior implementation, and two widget-level fixes failed and
were reverted, because a widget-level fix can only ever patch one of
several consumers. Fixed column offsets make mouse hit-testing arithmetic:
the chevron is hit when `col == 2·depth`. CJK and emoji are double-width,
so a `char`-count truncation overflows the border by one cell per wide
character. Mandible's own layout and the tool's own raw text place the
same flag at unrelated coordinates, which is why the parsed and raw views
never share scroll state. Wrapping preformatted content reflows spacing
that was part of its meaning, since the raw view is the tool author's own
layout. A rendered USAGE line is not: the parser already joined a usage
that wrapped over several physical lines into one logical line, so it is
mandible's own reconstruction and wraps by default (§16). Wrapping is
the user's choice in both views, because a wide screen and a narrow one
want opposite things from the same page.

**Implemented in.** `mandible-tui/src/render/mod.rs`,
`mandible-tui/src/sanitize.rs`, `mandible-tui/src/tree.rs`.

### 9.1 Tree rows: one node, one row

**Decides.** How one tree row is laid out and truncated.

**Rules.**

1. No wrapping in the tree pane, ever. Row index and node stay a
   bijection.
2. Summaries align to a computed column, `min(longest indent+name over the
   whole flattened row set, 40% of pane width)`, computed over all rows
   rather than the viewport. Stable until expand or collapse.
3. Truncate at a word boundary with `…`.
4. The name column never yields to the summary. A long name truncates the
   summary to nothing before truncating itself.
5. Summaries show only while the summary column leaves them room (§9.4,
   question 2): at least 20 columns, else the column is hidden rather than
   showing a few useless characters. A row whose own long name leaves its
   summary under 20 columns hides that row's summary only, never cutting
   it to a fragment. A name is cut with `…` only when the name alone does
   not fit the pane. Panes stack below 50 columns (§9.4, question 1).
6. An `unverified` marker (§5.4) takes the summary's column ahead of the
   summary, and the width ladder does not drop it. A plain word, not a
   glyph, so it survives a terminal with no color and no Unicode (§9.2).
7. `s` with this pane focused lists the siblings under each parent A to Z
   (§9.3 rule 20).

```
╭ git ───────────────────────────────────────────╮
│▾ git             the stupid content tracker    │
│    add           Add file contents to the ind… │
│  ▸ bisect        Use binary search to find th… │
│  ▾ stash         Stash the changes in a dirty… │
│      push        save your local modification… │
╰────────────────────────────────────────────────╯
```

**Why.** A row index that stays a bijection with its node keeps selection,
scrolling, mouse hit-testing, and filtering arithmetic rather than
bookkeeping. Truncation costs nothing in the tree pane, since the detail
pane shows the full text on selection and a tree summary only has to
disambiguate `push` from `http-push`. A viewport-derived summary column
jumps as you scroll, which is why the column is computed over the whole
flattened row set instead. A mid-word cut looks broken, so truncation
lands on a word boundary. Navigation without a summary is possible;
without a name it is not, which is why the name column never yields. An
`unverified` marker is the row's claim about whether the command exists at
all, not a convenience like the summary, so the width ladder never drops
it.

**Implemented in.** `mandible-tui/src/render/tree_pane.rs`,
`mandible-tui/src/tree.rs`.

### 9.1a Flag rows: one table, one column

**Decides.** How a flag's spelling and description align inside the detail
pane's flag list.

**Rules.**

1. The detail pane's flag list is a two-column table: spelling,
   description. A value placeholder belongs to the spelling it follows,
   measured with it, never given its own aligned column. A required value
   sits one space behind (`--env list`), or after the `=` its row writes
   (`--suffix=SUFFIX`); an optional one joins as §9.3 rule 6 says.
2. The description column is one number for the whole list, not a target
   some rows are allowed to miss.
3. A row too wide for the column starts its own first description line one
   space past its head, and returns to the column on every later line. It
   never pushes the column right for itself, and the spelling is never
   truncated to force alignment (§9.1: names win).
4. An outlier row is excluded from the measurement, not clamped to it. A
   row wider than 45% of the pane, spelling and placeholder together, does
   not get a vote; excluding it lets it run past the column while every
   other row stays aligned.
5. The column is never squeezed. When what the pane leaves the
   description is under 20 columns the section is laid out as a man page
   instead (§9.4): the head alone on its line, the description below it.
   Stacking (rule 6) belongs to the table layout only.
6. A flag row with more spellings than one short and one long is
   stacked, at every width the table layout is drawn at, whether or not
   the whole list would fit, so a row looks the same at any width. The
   first line holds the first short spelling, the first long one
   (`--name`, else the first one-dash word) and the placeholder after it,
   and starts in the column those spellings alone take (a lone long in
   the long column). The other spellings follow in printed order, wrapped
   at the commas inside the column, each line led by a dim `or` that ends
   at the long column, so the names line up with the section's longs on
   every row; the spellings keep their own style. The description starts
   on the first line and wraps in its own column beside the spelling
   lines; the row is as tall as the taller of the two. The section's
   description column is measured from first lines only. A spelling wider
   than the room left after `or` keeps the single-line head of rule 3. A
   section in the man layout never stacks: it joins every spelling on the
   head line.

**Why.** A placeholder column has to be as wide as the section's widest
placeholder, and every row would pay that width whether or not it takes a
value, so the placeholder rides behind its own spelling instead. Spelling
and placeholder are told apart by style (§9.2), not position. A column
most rows share and some don't is noise that looks like alignment, which
is why the description column is one number, not a target. A column
squeezed to a strip is worse than a different layout: at 20 columns a real
six-word flag description still reads as prose, below it breaks mid-word,
so below 20 columns the section becomes a man page whole, decided per
section, never per row, so one list never reads as two products. A row with five
spellings otherwise runs past the column and pushes its description right.
Stacking keeps the description at the column. The indent shows that the
extra lines belong to the row above, and `or` says how: they are other
names of the same flag, which a glyph or a colour cannot say.

**Implemented in.** `mandible-tui/src/render/detail_pane/`, stacking in
`stack.rs`.

### 9.2 The styling contract

**Decides.** The color and glyph budget for the whole UI, and what may be
drawn given a terminal that cannot be trusted to support any of it.

**Rules.**

1. One accent, spent only on information. Everything else is neutral:

| Element | Style |
|---|---|
| Node name | Default foreground |
| Selected row (list) | The whole row on the selection bar: the name in the accent, bold; summary and count in the selection text color, never the terminal default and never dim. Where the bar's colors cannot be drawn (rule 4), and under `NO_COLOR`, the whole row reversed and bold |
| Tree summary | Muted |
| Focused pane border | Accent; unfocused muted |
| Breadcrumb | Ancestors muted, leaf bold |
| Section heading (`DESCRIPTION`, `FLAGS`) | Its own rule's shade exactly, never bolder (§9.3) |
| Group divider | One step below the section heading, label and rule alike (§9.3) |
| Description preview pointer (§9.3 rule 19) | The section heading's grey; the rows above it are drawn as in the full text |
| **Flag spelling** | **Accent**, the payload the user came for |
| Value placeholder (`<FILE>`) | Muted italic |
| Negation notation (`[no-]` in `--[no-]name`, a leading `[!]`) | Muted; the names around it keep the spelling's accent |
| Flag description | Default foreground |
| Inherited flag group | Entire group muted |
| Deprecated | Muted + a `(deprecated)` tag |
| Search match characters | Underline, within the name only: the list's own name, and the spellings of a matching detail-pane row |
| Row that matches the search | List: bold. Detail pane: accent `▌` in its left margin (`\|` in ASCII); the row itself is not bold |
| Current match (detail pane) | The row the last jump or `n`/`p` landed on, the only one: its whole width inside the padding on the same bar as the selected list row, the spelling staying accent and underlined, the description in the selection text color; reversed where the bar is |
| Match count (list) | Muted, `  1 found`, right-aligned in a fixed 9-column slot with a 1-column margin before the border |
| Provenance footer | Muted |
| Low confidence, and an `unverified` node (§5.4) | Warning color, the one sanctioned exception to single-accent |

2. Seven roles carry every color mandible draws, and a theme gives a value
   to each:

| Role | Colors |
|---|---|
| `accent` | Flag spellings, the focused pane border, the selected name, key names in the `?` pop-up, the tab on show |
| `warning` | Low confidence, `unverified`, notices in the footer, and the problem notices of a page and of the verbatim view (§16) |
| `muted` | Muted text, including value placeholders and the pop-up's disabled rows |
| `section` | Section headings, label and rule, and the first fade row of a description preview |
| `group` | Group dividers, label and rule, and the second fade row of a preview |
| `selection` | The selection bar's background |
| `selection_text` | Text on the selection bar |

   A value is a name for colors 0 to 15 (`black red green yellow blue
   magenta cyan white`, then `bright-black` to `bright-white`) or a number
   from 16 to 255. A number below 16 in `config.toml` is read as that name.
   There is no hex and no RGB.

| Theme | accent | warning | muted | section | group | selection | selection_text |
|---|---|---|---|---|---|---|---|
| `default` | cyan | yellow | bright-black | 246 | 240 | 237 | 252 |
| `light` | 25 | 130 | 237 | 234 | 240 | 252 | 232 |
| `high-contrast` | bright-cyan | bright-yellow | 248 | 253 | 248 | 238 | 231 |
| `gruvbox-style` | 108 | 214 | 245 | 223 | 243 | 237 | 223 |
| `nord-style` | 110 | 222 | 102 | 109 | 60 | 238 | 255 |
| `dracula-style` | 141 | 228 | 103 | 117 | 60 | 238 | 231 |
| `catppuccin-style` | 183 | 223 | 103 | 146 | 60 | 236 | 189 |

   `custom` takes its seven values from `[colors]` and keeps them while
   another theme is chosen. A key the file lacks has the `default` theme's
   value. `none` draws no color. A theme changes colors and never bold,
   underline or reverse. The `default` theme draws what mandible drew
   before themes existed.
3. `DarkGray` is used for muted text, never `Modifier::DIM`.
4. `NO_COLOR` and `TERM=dumb` are respected, degrading to bold/reverse/
   underline only. There is no truecolor tier: named ANSI colors work at
   every depth that has color at all, and the numbers 16 to 255 need the
   xterm-256 palette. Depth is read from `COLORTERM`/`TERM`, never queried.
   Without that palette a role whose value is a number takes the named
   color the `default` theme gives it: accent cyan, warning yellow, and
   muted, section and group `DarkGray`. The selection bar keeps its colors
   only when both of its values are named, and is otherwise a reversed row.
5. Search matches are highlighted: every occurrence of every word is
   underlined.

#### What may be drawn, and what may not

6. A glyph may only be used if there is something legible to fall back to:

| Technique | Fails on | Failure mode |
|---|---|---|
| Box-drawing, block elements | non-UTF-8 locale, bare Linux console | falls back to `+-\|` |
| Color (named ANSI) | `NO_COLOR`, `TERM=dumb`, no TERM | falls back to bold/reverse |
| Bold, reverse, underline | almost nothing | — |
| **Italic, `DIM`** | **many terminals silently ignore them** | **must never be the sole distinction between two kinds of text** |
| Sixel / Kitty graphics | most terminals, most tmux, many SSH sessions | raw bytes on screen |
| Nerd Font icons | any machine without the patched font | `□`, meaning nothing |

7. Two glyph sets are chosen at startup from `LC_ALL`/`LC_CTYPE`/`LANG`,
   with `MANDIBLE_ASCII=1` as an override for a terminal that claims UTF-8
   and renders it badly anyway. A test renders a full frame over
   ASCII-only content and asserts no cell contains a non-ASCII symbol;
   content from the tool itself is exempt.
8. Markup handling is staged: prose is flattened to plain text today
   (`Text::sanitize_markdown`).

**Why.** Indexed colors resolve through the user's own terminal theme, so
mandible looks native in Solarized, Gruvbox, or a light terminal with no
detection logic; hardcoded RGB looks wrong in half of them. Several
terminals ignore `Modifier::DIM` outright or render it nearly invisible, a
portability trap that only manifests on someone else's machine. A
`COLORTERM`/`TERM` query needs the tty in raw mode before the TUI has set
it up and hangs on a terminal that does not answer, so depth is read, not
queried; an unrecognized terminal takes the fallback rather than a guess.
Underlining matched characters is the difference between "the list
changed" and "here is why this matched." Two properties decide what may be
drawn: detectability (`NO_COLOR`, `TERM`, and the locale can be inspected;
a terminal can never be asked what font it is using, which rules Nerd
Fonts out permanently) and how it degrades (losing color loses emphasis
and the text remains, losing the font loses the meaning and leaves a box).
This matters more here than for most TUIs because of where mandible gets
used: SSH'd into an unfamiliar machine, or inside a minimal container with
`LANG` unset, trying to work out a CLI you do not know. Polish that
evaporates exactly where the tool is most needed is not polish. The
better end state for markup keeps parsed spans in the IR so inline code
and link labels can be styled rather than stripped, once the plain-text
path is stable.

**Implemented in.** `mandible-tui/src/style.rs`, `mandible-tui/src/glyphs.rs`,
`mandible-core/src/config/colors.rs`.

### 9.3 The detail pane is sections, not tabs

**Decides.** The order, spacing, and column rules for the detail pane's
sections.

**Rules.**

1. The right pane is one scrollable document of sections, rendered in this
   order and only when non-empty: `DESCRIPTION`, `USAGE`, `POSITIONALS`,
   `FLAGS`, `MODIFIERS`, `ENVIRONMENT`, `EXAMPLES`. A long command
   description moves to the end (rule 19).
2. Empty sections do not render, and list-section headers carry a count:
   `FLAGS (41)`, `MODIFIERS (17)`.
3. Spellings collapse to one row: `-h, -?, -help, --help` is a single
   entry (§4.5).
4. Two spelling columns, set by the row's own shape. A short (one dash,
   one character) starts at the content area's true left edge; every long
   starts one short-prefix in, at the width of `-X, `. A row with only
   long spellings is preindented to that same place. A dashless spelling
   (a positional, a modifier letter, a variable name), and any row with
   more than two spellings, sits at the short column.
5. A repeatable positional renders `name...`. Only POSITIONALS uses it
   this way: a flag says the same thing by being accepted again
   (`-v -v -v`), never by an ellipsis on its spelling.
6. The value placeholder is part of the spelling and measured with it
   (§9.1a), never its own aligned column. A required value sits one space
   behind the spelling and has no brackets (`--max-count NUM`), unless the
   tool writes it after an `=` (`--suffix=SUFFIX`), which is drawn as
   written. An optional
   value draws its brackets around exactly what may be left out, joiner
   included: `--color[=WHEN]`, `-O[N]`, `--foo [FOO]`. In mandible's own
   notation, square brackets always mean may be left out; text quoted from
   the tool is shown as written. Only values carry them in the parsed view:
   a positional is drawn bare, and whether it is optional is read from the
   USAGE line above it, which shows the author's own brackets.
   A value the tool writes only as alternatives has no name to draw. That is
   two or more words joined by `|`, each lowercase letters and digits with
   `-` and `_` inside, bare or wrapped once in `{}` or `[]` (`y|n|ay`,
   `0|1`, `[no|yes]`, `{auto|manual}`). Such a spec is the entity's
   `choices`, and the placeholder is the muted mark `{…}`, which takes the
   optional brackets like a name (`--color[={…}]`). A capitalised word
   (`VG|Tag`) is a placeholder and stays as written, except in a list of five
   or more words with one of them lowercase (`none|HPUX|NetBSD|GNU|Linux`),
   which names its values as the tool spells them. A name the tool wrote
   (`--color=WHEN`) is kept. A positional named by a braced alternation
   (`{auto|manual}`) draws `{…}` too, with `...` when repeatable, and keeps
   the tool's text as its name for search and copy. A bare `device|file`
   operand names kinds of argument, so it stays as written.
7. A flag's or positional's `choices` render as their own `values:` line under the
   description, indented two columns past the shared description column
   (in the man layout, past the description's own indent),
   never folded into the description text or the spelling column. A
   choice's own per-value description, when the tool documents one,
   renders one further indent past `values:`, one `name  description` row
   per choice, in the same style; a flag whose choices all lack one keeps
   the single-line `values: a, b, c` summary, and the two forms may mix
   within one flag's list. A row with no description of its own carries the
   one-line summary in its description column instead, muted, so
   `-a, --activate {…}` and `values: y, n, ay` share a line; the man layout
   keeps the line below. A tool's own scope-flag columns (ffmpeg's
   `ED.VAS.....`) stay verbatim inside the description; mandible parses no
   meaning out of them.
8. A flag's own `env_var` cross-reference (§4.5) renders as its own
   `env: FOO` line, indented the same two columns past the description
   column as `values:`, never folded into the description. Distinct from
   the `ENVIRONMENT` section below: this is one flag's own row-level
   relation, not a variable documented as an item in its own right
   (docs/shapes.md S-166).
9. Capped shared column, per section. Every list section computes its own
   column, fitted to roughly the p90 row width, measured from the pane's
   left edge through the placeholder's end. Every description line in the
   section, first line and continuation alike, begins at that column.
   Never a per-row column, never a global uncapped one. A wrapped entry is
   one logical row for selection and scroll math.
10. A head that reaches the column pushes its own first line, and only
    that, never truncated and never moving the column for the section. A
    head too wide for the pane wraps within the head area, each line at
    its own spelling's column, description beginning on the line beneath
    at the shared column.
11. A narrow pane never moves the column (§9.1a): a section whose
    description would get under 20 columns is a man layout instead (§9.4);
    otherwise the column is where the p90 head puts it, never below two past
    the long column.
12. POSITIONALS is inset by two columns; the flag-shaped sections are not.
13. The vertical gaps are the container hierarchy: two blank rows above a
    section header, one above a ruled group divider, none below either,
    none above the first header on the page. Each count is exact, not a
    minimum, and belongs to the block that opens, never to the one that
    closes.
14. ENVIRONMENT is display-only: documented vars under an explicit heading
    only, no probing, no inferred cross-references (§4.5).
15. Group dividers are label-first, like the headers above them. A `group`
    renders once as its label at column 0 followed by a rule to the
    pane's edge, mixed case; rows beneath sit at the section's normal
    margin. Section headers are CAPS with a count, group dividers
    mixed-case without one.
    - A label drops the terminator its source gave it (a heading's colon,
      or the full stop of a label that is a whole sentence).
    - Three neutral steps, brightest first: pane borders, section header,
      group divider. Borders keep the terminal's own default foreground;
      the header's rule is a clear step below, the divider's a clear step
      below that.
    - The two rule shades come from the xterm-256 gray ramp, indices 246
      and 240. Without the extended palette both levels collapse to
      `DarkGray`, and §9.2's shape rule (CAPS-plus-count versus
      mixed-case) carries the distinction between the two inner levels on
      its own.
    - A label is drawn in exactly its own rule's style at both levels,
      same color, never bold.
    - A divider that opens its section drops its rule and its blank row,
      rendering its label alone at column 0 directly beneath the header.
      A divider later in the same section keeps both.
16. Descriptions wrap by default and are never cut. With wrapping on,
    nothing in a section is clipped; with it off (`w`, §9 rule 9) nothing
    wraps and the page scrolls sideways instead, every section in the
    table layout with each description on its row's one line. USAGE is
    mandible's own reconstruction too (§9 rule 9). Flag and positional
    descriptions are joined into one paragraph; a command's DESCRIPTION
    section keeps its preserved line breaks (§4.1), each logical line
    wrapped on its own at its own indent.
17. A range renders as `<start> ... <end>` with three dots, whatever the
    author wrote. It counts as a long name: shorts first, then the other
    longs in printed order, then the range, so `pigz` draws
    `-11, -0 ... -9`. It stays on the main line of a stacked row, and search
    finds both of its ends.
18. EXAMPLES is the last section, except for a long description's full
    text (rule 19). It prints the node's `examples`
    as the tool printed them: its lines, indentation and interior spacing,
    one blank row between examples, with no accent, dim or other styling of
    commands or comments. A long line wraps with its continuation rows hung
    `USAGE_HANG` columns past the line's own indent, as a wrapped USAGE form
    is, keeping interior spacing.
19. A command's own DESCRIPTION previews when it takes more rows than half
    the pane's inner height `H` (integer division) and the preview would
    hide at least six of them, measured as drawn at the current width and
    wrap mode (wrapping off counts its own lines). The preview is
    `max(6, H / 3)` drawn rows, so 6 at 80x24, 8 at 120x30, 11 at 160x40
    and 14 at 200x50. A pane of height zero never previews. The page then
    opens with `DESCRIPTION · preview` in the usual heading style, then
    those rows exactly as the full text draws them, with trailing blank
    rows dropped and nothing faded. Two rows follow: the ellipsis alone
    (`…`, `...` in ASCII) at the description's left edge, then
    `↓ full description at the end` (`v` in ASCII), right-aligned in the
    section heading's grey. The next section's heading follows that row
    with no blank row between; every other section break keeps its two.
    The page decides the form from its own rows alone, with no memory of
    how it was drawn before. The whole text sits under a plain
    `DESCRIPTION` heading as the last section, after EXAMPLES. Flag and
    positional descriptions are never previewed. Every layout decides
    again: a resize or the wrap toggle can turn the preview on or off.
    A description equal to the page's summary line, once every run of
    whitespace is one space and the ends are trimmed, is not drawn: no
    heading, no preview and no blank rows. The model and search keep both
    texts. Any other difference draws it as above (`docker attach`).
20. Sorting. `s` sorts the pane that has focus. Each pane keeps its own
    state for the session, so moving to another command keeps it.
    - The detail pane has three states: the tool's order, A to Z within
      each section, and A to Z over each section. The second keeps the
      group dividers and sorts the rows inside each group. The third drops
      the tool's own dividers and draws one sorted list per section. The
      `Inherited` group stays last and is sorted inside itself.
    - The commands pane has two states: the tool's order, and A to Z
      among the siblings under each parent.
    - The key is the row's bare name (`Spelling.name`: no dashes, no
      `[no-]`, no brackets), compared without regard to case. A row with a
      long name sorts by it, a row with only a short sorts by its letter,
      and a command sorts by its name. Equal keys keep the tool's order.
    - Only the rows of FLAGS, MODIFIERS and ENVIRONMENT and the commands
      move. POSITIONALS, USAGE, DESCRIPTION, EXAMPLES and the other prose
      are never sorted.
    - The selected command stays selected and in view. In the detail pane
      the row at the top stays at the top, scrolled into by the same
      number of lines, and a current search match stays in view.
    - The title names the state after the pane name: `· A–Z in sections`
      or `· A–Z` in the detail pane, `· A–Z` in the commands pane (`A-Z`
      in the ASCII set). When the title and the indicator do not both
      fit, the indicator goes first and the title is cut as it is
      without one (§9.4 rule 2).
    - In the verbatim view and on an `unparsed` page there is nothing to
      sort, and `s` says so in the status row.

**Why.** A label in a different shade or weight from the line running out
of it reads as two unrelated marks sharing a row, which is why a group
label is drawn in exactly its own rule's style. A second rule immediately
beneath the header's own would read as one doubled line, which is why an
opening divider drops its rule and blank row while a later one keeps both.
A section is a chapter and a group a paragraph within it, so the wider gap
before a section header marks the wider boundary. `Gray` is ANSI 7, the
default foreground in most themes, and below it there is only `DarkGray`,
one step for two levels; the sixteen named colors cannot express the two
inner shades this section needs, which is why the xterm-256 gray ramp is
read where available.

**Implemented in.** `mandible-tui/src/render/detail_pane/`.

### 9.4 Small terminals

**Decides.** What every size-dependent element does as the terminal
shrinks, and the only three questions allowed to decide it.

**Rules.**

1. Every size-dependent behaviour answers exactly one of three questions,
   and no other code compares a width or a height with a number. The
   constants and the three checks live in `mandible-tui/src/fit.rs`.
   - **SCREEN.** Do two panes fit side by side? At 50 columns and up the
     tree and detail panes sit side by side; below 50 one pane shows at a
     time and `Tab` switches. Under 30 columns or 10 rows nothing but one
     centred line is drawn: `Terminal too small (need 30×10). Enlarge the
     window or zoom out.` (the line breaks over rows only when the terminal
     is narrower than the sentence).
   - **ROOM.** Does a description get at least 20 columns? One constant,
     one function. For a detail-pane list section (`FLAGS`, `POSITIONALS`,
     `MODIFIERS`, `ENVIRONMENT`) the room is the pane width minus the p90
     of every head in that section, outliers included (not the capped
     figure §9.1a fits its column to), minus one. Decided per section. Room of 20 or more
     is the table layout of §9.1a, stacking included. Less is the man
     layout (rule 3). The tree's match-count column (§10 rule 14) is
     shown only while a summary would still get this room beside the
     column, its gap and its margin, 12 columns together. A
     tree summary column is shown while it leaves a
     summary 20 columns, else hidden; per row, a long name that leaves its
     own summary under 20 hides that row's summary only.
   - **USER CHOICE.** Wrapping, toggled with `w` in whichever view is
     showing (§9 rule 9). Wrapping off, the room rule does not apply: every
     section is the table layout, stacking included, with each description
     continuing on its row's one line, and nothing in the pane wraps.
2. When space runs out the order is the same everywhere: (1) the normal
   layout, (2) re-flow, (3) cut with `…` only where the full text is
   readable elsewhere, (4) scroll. Tree names and summaries, the tree and
   search titles and the detail title (cut from the left, so the current
   command stays visible: `… › name`) are cut. Status-bar hints are
   dropped whole, never cut. A flag, positional or choice description and
   every other piece of detail-pane text is never cut. A single token wider
   than the pane, in any wrapped text, hard-breaks at the pane edge. A name
   is cut in the tree only when it alone does not fit the pane; the full
   path is in the detail pane's title.
3. The man layout. The head sits alone, flush at the section's left edge
   (a long-only spelling loses its pre-indent), with every spelling joined
   (`-R, -r, --recursive`) and its placeholder, never stacked; a head
   longer than the pane wraps with a 2-column hang (`MAN_HEAD_HANG`), so a
   wrapped piece never lines up with the description. The description goes
   on the lines below, indented 4 from that edge and wrapped to the pane.
   `env:` and `values:` follow, indented as in §9.3 relative to the
   description. A `values:` table follows its flag: each value name on its
   own line and its description on the lines below, indented two more.
4. Prose (the summary, DESCRIPTION, USAGE, EXAMPLES) always wraps, hanging
   later rows of USAGE and EXAMPLES by `USAGE_HANG`, at every size. Only
   wrapping off stops it.
5. Markers. One family, one function (`fit::marker`), with the glyph set's
   ASCII fallback: `…` cut (`...`); `▲` `▼` more above or below (`^` `v`),
   the `?` popup's own; `◀` `▶` more to the sides (`<` `>`). `▲` and `▼` are
   bare glyphs, with no label, on the top and bottom border, in the same
   column: one rule cell in from the right corner (`─▲─╮`, `─▼─╯`), shown
   only while rows are hidden in that direction. A title never overwrites
   that cell and is cut to leave it free; the `?` popup's border follows the
   same rule. `◀` `▶` stand in the gutter beside each line cut at that edge,
   and never on a border. Every marker is part of its pane's frame and is
   drawn in exactly its border's style: the accent when the pane is focused,
   the plain border style when not (bold and plain under `NO_COLOR`).
6. Sideways position returns to column 0 on selecting another command, on
   a search jump to a flag, and on toggling wrap. `Esc` works in layers:
   close the `?` popup; else, if scrolled sideways, return to column 0;
   else back, as before.
7. The search box scrolls to keep the end of what is typed in view.
8. With wrapping off, a heading's rule (section header or group divider) still
   reaches the pane's right edge at any sideways scroll, and a rule never
   counts towards how far the pane scrolls or gets a `◀` or `▶`.
9. A re-flow (toggling wrap, resizing the terminal) keeps the item at the top
   of the pane at the top, in both views: the entity, heading or source line,
   offset by the rows of it already scrolled past, clamped to its new height.

| Element | Question | What it does |
|---|---|---|
| Tree and detail panes | SCREEN | Side by side from 50 columns, one at a time below |
| Whole screen | SCREEN | Under 30×10, only the too-small line |
| FLAGS, POSITIONALS, MODIFIERS, ENVIRONMENT | ROOM, per section | Table layout with room, man layout without; always table with wrapping off |
| Stacked spellings (§9.1a rule 6) | ROOM | Table layout only |
| `values:` tables | ROOM, with their flag | Table: unchanged. Man: name on a line, description two further in |
| Tree summary column | ROOM | Shown while it leaves 20 columns, else hidden |
| Tree row summary | ROOM, per row | Hidden for that row when its name leaves under 20; cut with `…` when longer |
| Tree names | cut | `…` only when the name alone does not fit |
| Pane and search titles | cut | `…`; the detail title from the left |
| Sort indicator (§9.3 rule 20) | cut | Dropped whole before its title is cut |
| Search box text | scroll | Shows the end of what is typed |
| DESCRIPTION, USAGE, EXAMPLES, summary | USER CHOICE | Wrapped with `USAGE_HANG`; hard-break of an over-wide token; wrapping off: one row per line |
| Raw view, `unparsed` fallback | USER CHOICE | Its own state, starting from `[ui] horizontal_scroll` (default: wraps); preformatted lines never re-flow |
| Detail pane rows hidden | scroll | Bare `▲` `▼` on the top and bottom border, one rule cell in from the corner |
| Detail pane columns hidden | scroll | `◀` `▶` in the gutter beside each cut line |
| `?` popup | SCREEN | Sized to the keys tab's content and clamped to the screen, the same size on both tabs; scrolls with its own `▲`/`▼`; its border label loses its path, then its other parts, before the corners are touched |
| Status bar | SCREEN | Unchanged: hints are dropped whole, the last two stay |

**Why.** The sizes at which a terminal's layout changes were scattered
across the renderer: 60 for summaries, 50 for stacking, 28 for a column
floor, 24 for the tree. A reader could not tell how a pane would look at a
given size without reading all of it. Three questions with one home mean a
size-dependent rule either answers one of them or does not belong. The
28-column floor squeezed a description into a strip, which is worse than a
different layout, so the table never squeezes and the man page layout takes
over below 20 columns of room. A name cut with `…` is only acceptable where
the whole name is readable elsewhere, which is why a flag's description,
the only place its words are written, is never cut. 30×10 is where the
smallest pages still read: at 30 columns the stacked panes are 28 and 26
columns wide, and under it the search and pane titles lose their words;
at 10 rows each pane keeps four lines, a head with its description beneath
it, and under it a pane shows a head and nothing to read.

**Implemented in.** `mandible-tui/src/fit.rs`, `layout.rs`,
`render/tree_pane.rs`, `render/detail_pane/` (`layout.rs`, `man.rs`),
`render/search_bar.rs`.

### 9.5 Settings and config.toml

**Decides.** The settings mandible has, where they are stored, which source
wins, what a bad file costs, and how the `?` pop-up changes them.

**Rules.**

1. Settings live in `config.toml` in the config directory:
   `$MANDIBLE_CONFIG_DIR` when set, else the per-OS default
   (`~/.config/mandible/` on Linux). mandible never creates the file at
   startup. It reads the file, and the settings tab writes it. The per-tool
   override files (§7 Tier F) are a separate mechanism in the same directory.
2. The keys, one level of sections:

| Key | Values | Default | Meaning |
|---|---|---|---|
| `[ui] raw_view` | `true`, `false` | `false` | Start in the tool's own `--help` view, as if `t` had been pressed |
| `[ui] horizontal_scroll` | `true`, `false` | `false` | `false` folds lines to the pane. `true` keeps each line on one row and scrolls sideways. One key for the parsed view and the raw view (§9 rule 9) |
| `[ui] description_preview` | `true`, `false` | `true` | `false` draws a long DESCRIPTION in full, in place, with no preview (§9.3) |
| `[ui] ascii` | `true`, `false` | `false` | Force the ASCII glyph set |
| `[sort] flags` | `"tool"`, `"az-sections"`, `"az"` | `"tool"` | The detail pane's starting state for `s` |
| `[sort] commands` | `"tool"`, `"az"` | `"tool"` | The commands pane's starting state for `s` |
| `[colors] theme` | `"default"`, `"light"`, `"high-contrast"`, `"gruvbox-style"`, `"nord-style"`, `"dracula-style"`, `"catppuccin-style"`, `"custom"`, `"none"` | `"default"` | The colors (§9.2). `none` draws no colour, exactly what `NO_COLOR` gives |
| `[colors] accent`, `warning`, `muted`, `section`, `group`, `selection`, `selection_text` | A name, or a number 16 to 255 (§9.2) | The `default` theme's value | Read when `theme = "custom"`, and kept whatever theme is chosen |

   A theme is a value that yields the palette, so a new theme is a new
   value. There is no search-mode setting and no key-binding setting.
3. Precedence is environment variable, then file, then default. `NO_COLOR`
   and `TERM=dumb`, like output that is not a terminal, act as
   `theme = "none"`. `MANDIBLE_ASCII` beats `ascii`.
4. A key that is unknown or has a bad value costs only that key, which
   keeps its default, and every other key still applies. A file that does
   not parse gives the defaults for every key. Either way the footer shows
   one line in the warning style from startup until the first key press:
   `config.toml line 7: unknown key "srot", ignored`, or
   `config.toml line 7: bad value for flags, ignored`. With several
   problems it reads `2 problems in config.toml: line 7: ...` and names the
   first. The line has the footer's margin on both sides and is cut with
   `…` when the row is short. The settings tab does not show it. Each
   problem is also logged at warn level.
5. The `?` pop-up has two tabs, `keys` and `settings`, switched with `Tab`.
   The title reads `help · keys  settings`, the tab on show in the accent
   and the other muted (bold and plain under `NO_COLOR`). `?` opens it on the
   keys tab. `Esc` or `?` closes it, and no other key does.
6. The keys tab is the key bindings as plain text with nothing selected.
   `↑`/`↓` scroll a line at a time when the content overflows. Its border
   label is `↑↓ scroll · Tab settings · Esc close`.
7. The settings tab lists these rows under the muted bold headings VIEW,
   SORT and COLOURS, a label column then a value column, with no file key
   names:

| Heading | Row | Values |
|---|---|---|
| VIEW | Open in the tool's own --help | off, on |
| VIEW | Scroll long lines sideways | off, on |
| VIEW | Description preview | on, off |
| VIEW | ASCII glyphs | off, on |
| SORT | Flags | tool order, A–Z in sections, A–Z |
| SORT | Commands | tool order, A–Z |
| COLOURS | Theme | default, light, high-contrast, gruvbox-style, nord-style, dracula-style, catppuccin-style, custom, none |
| COLOURS | Accent, Warning, Muted text, Section heading, Group heading, Selection, Selection text | A name or a number 16 to 255 |

   `↑`/`↓` move the highlight from row to row, skipping headings and blank
   lines, and the tab scrolls to keep it in view. `←`/`→` step the value and
   wrap around. The highlighted row is the grey bar of the commands pane
   (§9.2), reversed where that bar is, and its value is drawn `‹ value ›`.
   The border label is `↑↓ choose · ←→ change · Tab keys · Esc close · saved
   to <path>`, with `~` for the home directory. The path takes at most 30
   columns: a longer one is cut from the left at a separator to `…/` (`.../`
   in the ASCII glyph set) and the longest tail of whole components that
   fits, at least the file name. When the border is short the
   path goes first, then the leading parts, and the corners and one rule
   cell beside each stay.
8. A row an environment variable decides (`MANDIBLE_ASCII` for ASCII glyphs,
   `NO_COLOR` or `TERM=dumb` for Theme) is muted, shows its value as
   `on (MANDIBLE_ASCII)` or `none (NO_COLOR)`, has no `‹ ›`, and ignores
   `←`/`→`. `NO_COLOR` and `TERM=dumb` also disable the colour rows. While it is highlighted the border says `set by MANDIBLE_ASCII:
   unset it to change this here · Tab keys · Esc close`.
8a. The seven colour rows sit under Theme, indented, and are always shown.
   Under any theme but `custom` they are muted and disabled, show that
   theme's values, and `↑`/`↓` skip them. Under `custom` they are enabled.
   `←`/`→` step the value through one sequence, 0 to 15 by name and then 16
   to 255, wrapping at both ends: `... bright-cyan`, `bright-white`, `16`,
   `17` ... `255`. `Enter` opens typing for the row, drawn `› 17▏`, which
   takes a name or a number; the row's block and sample follow once the
   text is a valid color, `Enter` sets it, `Esc` gives it up, and invalid
   text with `Enter` changes nothing and stays in typing. Typing takes every
   key, so `Esc` ends the typing and does not close the pop-up. The border
   label reads `Enter set · Esc cancel` while typing, and on an enabled
   colour row `↑↓ choose · ←→ change · Enter type · Tab keys · Esc close`.
8b. Every colour row, enabled or not, shows its value as plain text, then a
   block `██` in that color (`##` in the ASCII glyph set; for Selection the
   block is the background color), then a sample drawn as mandible draws
   it: `--squash` (accent), `config.toml line 7` (warning), `Record changes
   to the repository` (muted), `FLAGS (41) ───` (section), `Commit message
   options ───` (group), ` commit ` on the bar in the accent (selection),
   ` Record changes ` on the bar (selection text). When the pop-up is narrow
   the samples are cut first, on all seven rows together, then the blocks,
   and a row keeps the pop-up's margin on both sides. Where `NO_COLOR` or `theme = "none"` draws no
   color, the rows are muted and show the value alone.
9. Every change applies at once: the theme or a color recolours, the glyph set swaps,
   a sort re-sorts the panes as `s` would and sets that pane's state,
   Scroll sets both views' wrap state, Description preview redraws the page,
   and the first row switches the view. The Scroll row shows the view on
   screen. Each change is saved at once to its own key only, with the
   comments, the order and the unknown keys of the file left as they are.
   The file and its directory are created if missing. A file that does not
   parse is left alone. A failed write puts `could not save config.toml:
   <reason>` in the footer in the warning style until the next key press,
   and the setting stays applied for the session.
10. The page cache key includes the palette, the glyph set and the
    description preview setting (§9 rule 12).

**Why.** The settings a person reaches for are the ones the screen already
shows, so they change where they are seen and the choice survives the
session. One line in the footer reports a bad file where a person sees it
first, and costing only the bad key keeps one typo from resetting the rest.
A variable outranks the file because it is the stronger statement of intent
and is often set by the terminal, so its row says who set it instead of
silently ignoring the arrow keys. Editing the file in place with a
comment-preserving writer keeps a hand-edited file hand-editable.

**Implemented in.** `mandible-core/src/config/`,
`mandible-tui/src/settings.rs`, `mandible-tui/src/app/settings_keys.rs`,
`mandible-tui/src/render/help_overlay.rs`,
`mandible-tui/src/render/help_settings.rs`,
`mandible-tui/src/render/help_colours.rs`, `mandible/src/app_runner.rs`,
`mandible/src/about.rs`.

---
---

## 10. Search

**Decides.** How every documented entity, not only commands, becomes
findable, and how a match is shown in context.

**Rules.**

1. One matching rule serves both modes. A row matches when its text
   contains every space-separated word of the query, compared without regard
   to case. A dash is an ordinary character, so nothing looks at how the
   query starts. Letters are never picked from scattered places. The
   matching is plain code over each entry's lowercase haystack.
2. Index entries are `NodeRef`s, and every entity gets its own entry:
   addressed by `NodeRef::Flag`, whose `key: FlagKey` covers both shapes an
   entity's name can take, `Long`/`Short` for a flag's dashed spelling and
   `Name` for a dashless entity's bare `primary_name()` (a positional's
   placeholder, a modifier's letter, an environment variable's name, §4.5's
   three dashless `EntityKind`s). Each entry's haystack is every spelling
   as the page draws it, `value_name`, the drawn value, the names of its
   `choices`, and description, the same shape for every kind, dashless spellings indexed with no dash
   prefix. Search text is built from the same model pieces the detail pane
   draws from (`Spelling::render`, `Entity::value_text`), so what is on
   screen can be typed. A `--[no-]x` spelling is indexed as both `--x` and
   `--no-x`, never as the `[no-]` notation. An abbreviation bracket is
   indexed as drawn and in full (`-r[esolve]`, `-resolve`). A value drawn
   against its spelling is indexed joined to it (`--color[=WHEN]`,
   `-O[N]`, `@<file>`), and a repeatable positional with its ellipsis
   (`FILE...`). A range is indexed at the two ends the page draws and
   nowhere between: `-0 ... -9` is found by `-0` and `-9`, never by `-5`.
   A command is indexed by its name and its aliases.
3. Selecting a result selects the parent command and scrolls the detail
   pane to that entity's own row, in whichever of
   FLAGS/POSITIONALS/MODIFIERS/ENVIRONMENT section documents it (§9.3),
   exactly as a flag result always has.
4. Two match modes, name-only by default. `/` opens the box in name mode;
   pressing `/` again toggles wide mode, the combined haystack (name +
   summary + description + entity value), shown in the search bar's
   title.
5. Name mode matches the words against a command's name, or against every
   spelling of an entity as typed (both `--squash` and `--no-squash` for a
   negatable flag, and a range's far end). The words may fall in different
   spellings, so `no verify` finds `--no-verify` and `cherry pick` finds
   `cherry-pick`. `size` finds `--blocksize` and `root` finds `--sysroot`.
   `run` finds `--no-trunc`: the rows it adds are visible noise, and the
   rule never loses a row that contains the query.
6. Wide mode applies the same rule to the larger text: an entity's
   spellings, value name and description, or a command's name, aliases and
   summary. A hit where every word starts a word ranks above one where a
   word begins mid-word, and a name starting with the query ranks above
   both. Entities of one command in the same rank group stand in page
   order, so the jump lands on the topmost.
7. Filtering preserves hierarchy: matching a node force-expands its
   ancestor chain and the tree renders normally with non-matching siblings
   hidden.
8. Matching finishes inside the keystroke that changed the query, so a
   result is final when it is read. The index is rebuilt at most once per
   event-loop iteration after the tree changes.
9. Ranking only chooses the first jump target. It never hides a row and
   never reorders the tree. Name mode ranks its matches in tiers: an exact
   name (letter for letter before apart from case: `-s` before `-S`), then
   a name that starts with the query, then a name where a word starts with
   it (the start of the name, or right after a `-` or `_`), then a name
   that only contains it. A multi-word query is ranked by its first word.
   Within a tier commands come before entities, then the shallower path
   comes first, then the tree's display order, then an entity's place on
   its command's page, top to bottom, and any remaining tie keeps the
   index's order. `/rebase` ranks `git rebase` above `git submodule`,
   whose `--rebase` flag only reaches the word tier. The tree's display
   order and an entity's place on its page are the order the panes draw
   them in, so they follow `s` (§9.3 rule 20). `n` and `p` keep walking
   the page top to bottom.
10. The result list is one list. The tree rows, the title count and the
    jump all come from it, so the jump never lands on an item the tree
    does not show. The cursor goes to the row of the first-ranked match: a
    command's own row, or an entity's parent command with the detail pane
    scrolled to the entity. Rows keep the tree's display order (rule 7),
    so the first-ranked match may sit below other matching rows, and
    `↑`/`↓` walk the rows in the order shown.
11. A search with no match shows `No matches for "<query>"` in the
    commands pane in place of the rows, and the title counts 0. The
    cursor and the detail page are the row's from before `/` while typing
    (a later keystroke that matches jumps again), and `↑`/`↓` do not move
    the hidden cursor. A keystroke never shows the unfiltered tree or the
    notice for a query that has matches.
12. Search has two states. While typing, the bar shows `›` and the
    keyword. `Enter` jumps to the first match and focuses the commands
    list, keeping keyword and filter; the bar then shows the keyword
    without the marker. `Esc` while typing cancels: keyword and filter
    clear and the cursor returns to the row it was on before `/`. `Esc` in
    the filtered list clears keyword and filter and the cursor stays on
    its row, opening that row's ancestors if the filter alone was
    showing it. `/` in the filtered list reopens the box with the keyword,
    editable, and `Enter` jumps to the first match again.
13. Marking. A commands-list row that matched, by its own name or by one
    of its entities, is bold; the letters of its own name that matched are
    underlined, every occurrence of every word, and a row shown only so its
    descendants keep their shape stays plain. The selected row is on the selection bar (§9.2). On the
    selected command's page every entity row that matched, in the current
    mode, has the accent bar `▌` in its left margin column (`|` in the
    ASCII glyph set) and every occurrence of every word in its spellings
    underlined, including the `no-` of a `[no-]` spelling when the `--no-`
    form matched; the row is not bold. The current match, the entity the jump or `n`/`p`
    last landed on, is the only row on the selection bar, across its whole
    width inside the padding and over every line it wraps to. There is
    none until a jump or `n`/`p` sets one, and a manual scroll ends it.
    This holds under `NO_COLOR`: the bar is a glyph, underline is a
    modifier and the current match is reversed. The jump target scrolls
    into view as before.
14. Counts. A list row with matching entities ends in a muted count
    right-aligned in a slot of fixed width 9, `  1 found`, ` 14 found`,
    `99+ found` from 100 up, followed by a margin of one column before
    the pane border. The slot is reserved for every row while any row has
    a count, so no row changes width, and a summary is cut before it.
    The slot, its 2-column gap and the margin take 12 columns. They are
    reserved only while a summary would still have ROOM beside them
    (§9.4); a narrower pane drops the counts first. A row that matched
    only by its own name has no count. Wide mode counts the entities its
    match returned.
15. `n` and `p` step through the selected command's matching entity rows
    in page order, from the commands list or the detail pane, wrapping at
    the ends, and set the current match. `N` and `P` do the same, because
    command letters work in either case (§2). They do nothing without an
    active search, and the footer names them (`n/p match`) only while one
    is active.
16. Suggestion. While the box is being typed in, a dim suggestion follows
    the typed text and never changes the input. It shows where `Enter` will
    take you, which is the first jump target's best spelling (or a
    command's name). When that spelling continues the input, ignoring
    case, the rest of it is shown inline: `--sq` shows `uash`. Otherwise,
    when the match is in the middle of the spelling or the query has
    several words, the suggestion is `   → <spelling>` (`   -> ` in the
    ASCII glyph set): `/math` shows `→ --name-math-flag` and `cherry pick`
    shows `→ cherry-pick`. Nothing shows when the spelling is the input.
    When nothing matches, the suggestion is `   → <name>`, where the name
    is the command name or entity spelling with the fewest edits from the
    whole input, at most 2 whatever the length of the input. Among names
    with the same number of edits, the one sharing the longer beginning
    with the input wins (`--sqas` suggests `--squash`, which shares `--sq`,
    over `--stat`, which shares `--s`), then the earlier row of the tree,
    then the earlier line of its page. Under `NO_COLOR` the suggestion is
    italic and dim, so it stays distinct from the typed text. `Tab` in the
    box replaces the input with the suggested spelling or name, whichever of
    the three shapes is shown, and searches again, so the jump lands on it;
    without a suggestion `Tab` does nothing. `Enter` is unchanged. The
    footer names `Tab accept` in place of `Tab pane` whenever the box has
    focus, with or without a suggestion.

**Why.** Revision 1 folded flag names into the parent command's
haystack, so searching `--squash` selected `git rebase` rather than the
flag; since finding what a tool documents is the product's core job (§1),
and a tool documents more than flags (`ar`'s modifier letters,
`bpftrace`'s environment variables, a command's positionals), every entity
now gets its own entry. Matching one combined haystack by default is
correct and looks arbitrary: searching `branch` in `git` returns `switch`
via "Switch branches", and since only name matches are underlined, nothing
on screen explains why that row is there. Name mode is the default because
its results explain themselves. A fuzzy subsequence test made the mode feel
broken: searching `run` in `docker` surfaced `--no-trunc`'s parent command,
since `--no-trunc` contains r-u-n in order, so letters from scattered
places never match. A word-start test came next and lost rows a reader
expects: `--blocksize` for `size`, `--sysroot` for `root`. It also needed
rules about how the query starts, which no one could see. One contains
rule has no hidden cases, and the tiers keep the best match first. The
suggestion covers the cost of typing a spelling out: it shows where the
jump will land, and offers the nearest name after a typo. A flat result list rendered with `depth = path.len() - 1` produces
indentation pointing at ancestors that aren't on screen, which is why
matching force-expands the ancestor chain instead; with a flat list,
expand/collapse keys would mutate state nothing reads. Matching is plain
code because `nucleo` 0.5's substring atoms missed `--squash` typed in
full against a row containing it.

**Implemented in.** `mandible-search/src/lib.rs` and
`mandible-tui/src/search_rank.rs`.

---

## 11. No cache

**Decides.** Whether extraction results persist on disk between runs.

**Rules.**

1. There is no on-disk extraction cache. Revision 2 specified one, keyed on
   binary identity plus a build-time source fingerprint. Revision 3
   removes it.
2. If a cache is ever reintroduced, the only acceptable design is
   revalidate-rather-than-guess: store a hash of the tool's root help
   output, and re-probe that single command on open (one subprocess,
   ~40 ms) to decide whether the cached tree is still valid. Guessing from
   file metadata is not acceptable.

**Why.** A cache key can only observe the things it hashes, and help
output routinely changes while every hashed input stays identical:

- `docker` gains subcommands when a plugin is installed. The docker binary
  is untouched.
- `git` gains subcommands from any `git-*` on `PATH`, and from aliases in
  `~/.gitconfig`.
- `kubectl` behaves the same way with its plugins.

No fingerprint over the binary catches any of these. A cache that is
usually fresh is a cache that will be confidently wrong at some point, and
this project already shipped one staleness bug whose only symptom was a
correct fix appearing not to work. Removing it is affordable because lazy
node-at-a-time extraction (§5.2) means a launch only ever extracts the
root: 179 ms for `git`, 221 ms for `docker`, against the 10.5 s that eager
whole-tree extraction cost [M-3]. That is well inside the budget for a TUI
a human then reads for seconds.

**Implemented in.** `mandible-extract/src/runner.rs`.

---

## 12. Implementation roadmap

**Decides.** The phase order the build followed, and each phase's exit
criteria.

**Rules.**

| Phase | Scope | Exit criteria |
|---|---|---|
| **0 — foundation** | Workspace; `mandible-core` (IR, `Text::sanitize`, `Provenance`, `Authority`, merge, `NodeRef`); `mandible-extract/exec` (§6); cache crate; packaging skeleton (LICENSE, NOTICE, README, CI) | `cargo test` green; the exec-policy test passes; the "no `Command::new` outside `exec/`" test passes |
| **1 — Tier A + TUI** | carapace snapshot + indexed loader; full tree/detail/status TUI; caching | `mandible git`, `mandible docker`, `mandible gh` render full trees with real descriptions in **< 200 ms** from cache and **< 1 s** cold |
| **2 — Tier B** | `winnow` help-text grammar, recursive per-node, stdout+stderr, groups, confidence | `mandible curl`, `mandible tar`, `mandible openssl`, `mandible ip` all produce useful trees; coverage harness reports its first scoreboard |
| **3 — lazy + search** | Node-at-a-time runner, background warm, search index over commands **and** flags, hierarchy-preserving filter | `mandible kubectl` interactive in < 1 s; typing `--squash` selects the flag, not the command |
| **4 — Tier E + C** | cobra two-probe protocol with depth cap/visited set/alias detection; clap `CompleteEnv`; zsh `_arguments` then bash | A cobra tool absent from the catalog renders correctly; a `completion`-only tool renders correctly |
| **5 — Tier D + F** | Pure-Rust roff subset parser (feature-gated, **off by default**), generator survey first, multi-page discovery; user overrides | A generator survey with go/no-go per generator; `ssh` and `bash` gain prose where they have none today ([M-14]). Not `git`, its pages carry zero `.TP` and its flags come from `-h` instead ([M-16]) |
| **6 — distribution** | crates.io release, `cargo-deb`/`cargo-generate-rpm`, man page for mandible itself, shell completions | `cargo install mandible` works; `.deb` and `.rpm` install cleanly |

Deliberately not on the roadmap: local NL search (§17).

**Why.** Phases are reordered from revision 1 by measured payoff. Tier A
is 740 tools and 48k descriptions for zero subprocesses [M-1], so it was
the fastest path to a product that is actually useful, and it still
exercised the merge against Tier B.

---

## 13. Testing & the coverage harness

### 13.1 The coverage harness

**Decides.** How "no per-tool adjustment" is measured fleet-wide, rather
than judged tool by tool.

**Rules.**

1. `cargo xtask coverage` runs extraction across every executable on
   `PATH` and emits a scoreboard: tool, tier(s), nodes, flags,
   `%flags_text`, ms, status. The scoreboard is checked into the repo and
   diffed on every parser change.
2. The regression gate: the `%flags_text` aggregate and the `no-tier`
   count may never worsen. `%flags_text` is `described / describable`,
   not `described / total`. A flag whose only source structurally cannot
   supply a description (`Source::HelpTextSynopsis`) is excluded from the
   denominator rather than counted as a miss. See Appendix B for the
   rename from `pct_described`, and [M-15] for the measurement that
   forced it.
3. A structure-sanity column counts nodes whose name fails
   `^[a-z][a-z0-9_.-]*$`, and nodes with no flags, no children, and no
   summary. A tool with a nonzero count is marked `suspicious`, gated the
   same as `no-tier`. See [M-10] for the defect this column exists to
   catch.
4. Two detectors re-examine text the pipeline already captured, adding no
   new probes:
   - Misattribution (`xtask/src/misattribution.rs`) flags a flag
     description that also contains another flag's literal spelling,
     attested at a column-aligned position elsewhere in the raw text, a
     multi-column options table read as a single column.
   - Existence (`xtask/src/existence.rs`) checks that every
     help-text-sourced subcommand name and flag spelling occurs literally
     in the tool's own captured text, guarding against invented nodes.
5. Both detectors report a scoreboard column and a footer field; neither
   is gated. A brand-new detector with no fleet baseline must not fail a
   build the first time it runs.
6. Every scoreboard carries a literal `accuracy: unmeasured` line. The
   audit (§13.1c) is the only instrument that measures correctness.

**Why.** Without a fleet-wide scoreboard, a grammar change is judged only
against the tool someone happens to be looking at, and a fix to one tool
can silently regress another. A reader can never mistake presence-of-text
for correctness, which is why `accuracy: unmeasured` is stated on every
run rather than implied by silence. A coverage metric that can be
satisfied by the failure mode it exists to detect is worse than no
metric, because it converts a silent bug into a confidently reported
success. §13.1b states this as five rules; [M-21] records the incidents
that produced them.

**Implemented in.** `xtask/src/coverage/`, `xtask/src/misattribution.rs`,
`xtask/src/existence.rs`.

### 13.1a The framework-support workflow

**Decides.** What CI reports about framework support, per run.

**Rules.**

1. A CI workflow reports, per run, which frameworks mandible supports and
   how well, rendered into the run summary. Two jobs:
   1. Framework matrix: install one representative tool per supported
      framework and assert that mandible identifies the framework and
      extracts a non-trivial tree.
   2. PATH sweep: run the coverage harness over the runner's own `PATH`,
      at zero installation cost.
2. The summary table carries, per framework: tools detected, flags
   extracted, `%flags_text`, and pass/fail.
3. The gate fails on regressions in `no-tier`, `suspicious`, or
   framework-detection failures.

**Implemented in.** `.github/workflows/frameworks.yml`,
`.github/workflows/path-sweep.yml`.

### 13.1b Metric design rules

**Decides.** The rules a gated metric must satisfy to stay trustworthy as
the pipeline changes under it.

**Rules.**

1. A gated metric must be monotone under added true information. An
   improvement that adds correct data and loses nothing must never
   worsen a gated number.
2. A denominator is conditioned on what the source could have provided. A
   flag whose only source cannot supply a description is excluded from
   `%flags_text`'s denominator, not counted as a miss. Its spelling still
   counts in the raw, ungated flag total.
3. A status derived under resource pressure states a fact about the
   machine, not the parser. A wall-clock-derived signal must not silently
   flip a correctness gate. Where a timing assertion is not itself the
   safety property under test, it is demoted to a non-blocking warning
   with a wide margin; where it is (`exec::spawn`'s process-group-kill
   test), it stays blocking.
4. A name is part of a metric's design, not decoration. A name a reader
   could mistake for a stronger claim than the metric makes is a defect.
   `pct_described` was renamed `pct_flags_with_text` for this reason
   alone; the computation did not change.
   `xtask::coverage::parse_aggregate_footer` still reads a scoreboard's
   old `pct_described=` key for backward compatibility and never writes
   one; see Appendix B for both renames.
5. A mass status promotion must carry its own spot-audit stratum, drawn
   at random, never asserted from the aggregate that produced it. Any
   change promoting more than a handful of tools to `ok` must include a
   spot-audit of 5 to 10 randomly drawn promoted tools, recorded in the
   audit manifest as its own stratum. `xtask audit spot-audit --event
   <name> --promoted <tool,...> --sample <n> --draw-seed <seed>` draws
   reproducibly, via the same per-stratum seed mix the frozen queue uses,
   and tags each drawn tool with its own `spot-audit:<event>` row,
   distinct from the ordinary strata and from `forced-inclusion`. A
   promoted tool already present in the manifest is tagged into the new
   stratum without its prior verdict, note, or amendment history being
   touched; only `xtask audit amend` may change a verdict.

**Why.** `pct_flags_with_text` learned rule 1 the hard way when a
usage-synopsis grammar recovered thousands of real flags and the ratio
fell, because every recovered flag counted as undescribed against a
source that could never have described it ([M-15]). [M-21] records this
incident alongside four more of the same shape: an inflated ratio from
fabricated nodes ([M-10]), a conflated status from an unrelated property
([M-16]), a false regression from timing under load, and a name
(`%described`) that read as an accuracy claim it never earned. A clean
corpus and a clean sweep-diff prove nothing regressed; neither looks at a
single promoted tool with a human eye, which is why rule 5 requires a
spot-audit.

**Implemented in.** `xtask/src/coverage/`, `xtask/src/audit/`.

### 13.1c The audit instrument: comparing against truth

**Decides.** How a parsed tree is checked against truth rather than
against itself.

**Rules.**

1. `xtask audit` and `mandible --review` are the first instruments to
   compare output against independently established truth: a human reads
   a tool's own raw `--help` text beside the parsed tree and judges it.
   Misattribution and existence (§13.1) each compare the parser's output
   against itself instead.
2. Subcommands (`xtask audit <subcommand>`): `sample` draws and persists a
   sample; `review` is the interactive terminal loop; `emit`/`ingest` are
   its non-interactive twin, since CI has no tty (AGENTS.md §3.6):
   `emit` writes every pending pair to a file, `ingest` reads a verdicts
   file back; `report` renders accuracy; `fixtures` turns a reviewed tool
   into a staged `corpus/`-shaped fixture, a `correct` verdict becoming a
   real `expected.snap` and a `wrong`/`incomplete` verdict becoming
   `[xfail]` with the reviewer's note as `reason`. `mandible --review
   <SEED>` (§5.3) reviews the same manifest inside the real TUI.
3. The draw is stratified, deterministic, and force-includable, via a
   frozen queue (§13.1d): `xtask audit freeze` classifies every tool once
   and shuffle-stratifies the result into an ordered queue, and `xtask
   audit sample` advances that queue's cursor. A tool can additionally be
   force-included, but only with a recorded reason
   (`audit/force-include.txt`); force-included entries are tallied under
   their own `forced-inclusion` stratum, never blended into the random
   draw.
4. Verdicts are `correct`, `incomplete`, `wrong`, or `skip`. A `wrong` or
   `incomplete` verdict must carry a note, enforced identically in the
   TUI and in `ingest`. `correct` and `skip` do not require one. `skip`
   is recorded, occupying its slot and appearing in `audit report`,
   excluded only from the accuracy ratio. Which of `wrong` and
   `incomplete` a tool received is never load-bearing anywhere
   downstream: `accuracy_over` collapses both into one judged-defect
   bucket, the note requirement is identical for both, and a
   defect-family label is derived from the note and the fixture, never
   from which word was chosen.
5. Three pre-tagged known-defect classes are computed at sample time and
   shown to the reviewer before they record a verdict, so confirming is
   free and overriding is one token:
   - K1: a single-dash long option mis-parsed as a short flag plus a
     value (`-fdump-scos` stored as `-f` with value `dump-scos`). The
     same `short.is_some() && long.is_none() && value_name.is_some()`
     shape is also produced by a collapsed short-flag bundle and by a
     repeated flag letter (`-vv`); a detector for one fires on the other
     two unless it inspects what the value text actually is. All three
     now have a separate, calibrated detector and a shipped repair,
     ratchet-gated at zero. [M-21] has the fleet numbers.
   - K2: the existence detector's own tokenizer gap, not a parser defect.
     Closed: characterized on a full sweep and repaired down to a small,
     genuine residual. [M-21] has the numbers.
   - K3: a subcommand stub whose help was never fetched, because the
     attestation gate refused to probe a name with no recognized
     `--help` heading, or because the single-pass extraction never
     reached it.
6. Display-only findings are excluded from the accuracy denominator,
   never from the record. A `wrong`/`incomplete` verdict sometimes lands
   on a rendering defect (`mandible --review`'s own TUI mis-rendering a
   correct extraction) rather than a parse defect. `skip` cannot record
   this, since the defect was judged and real. The `display-only`
   [`mandible_core::audit::DEFECT_FAMILIES`] label marks it, and
   [`Entry::is_display_only`] excludes it from every accuracy view while
   the verdict, note, and fixture stay exactly as recorded; `audit
   report` prints excluded findings in their own section plus an
   `out-of-scope` column. `display-only` must be an entry's only family:
   a genuine parse-shape family riding alongside it blocks the exclusion
   rather than granting it.
7. `audit report` states accuracy per stratum with a Wilson 95%
   confidence interval, never a bare percentage, and also reports
   accuracy with each known class (K1/K2/K3) excluded.
8. Scope: the audit measures flag accuracy and command/subcommand
   accuracy only. A node's own prose description and usage-section
   formatting are out of scope. A flag's description attached to the
   wrong flag is in scope, since that is flag data misattribution; the
   node's own prose description is not.
9. `audit/<seed>.toml` is tracked, since an accuracy claim must carry its
   evidence in git rather than depend on one contributor's machine.
   `audit/<seed>/fixtures/` is not: it is staging output, reviewed and
   deliberately promoted into `corpus/`.

**Why.** A defect-family label derived from the note rather than the
chosen verdict word keeps K1/K2/K3 and every other family comparable
regardless of which of `wrong`/`incomplete` a reviewer picked. The audit
has not finished running. This section documents the instrument, not a
result: no accuracy number is stated here. The result belongs in
Appendix A as [M-20], once the audit completes.

**Implemented in.** `xtask/src/audit/`, `mandible-core/src/audit.rs`.

### 13.1d The frozen sampling queue

**Decides.** How successive audit draws stay comparable over time.

**Rules.**

1. `xtask audit freeze` sweeps `PATH` (or a pinned `--tools` list) exactly
   once, classifies every tool, shuffle-stratifies the result with a
   recorded seed, and writes the ordered queue to `audit/queue.toml`.
2. `xtask audit sample` only ever advances that queue's cursor and merges
   the slice into a verdict file, no re-probing, no reclassification, at
   draw time.
3. `queue.toml` records a freeze date and a population hash, so staleness
   can be detected (`xtask audit freeze --check`, a directory listing, no
   probing) without rewriting anything.
4. Each stratum is independently shuffled, then merged by a fractional
   rank within its own stratum, so any prefix of the frozen queue is
   itself a proportionally stratified sample, not just the queue as a
   whole.
5. `xtask audit freeze` persists every `(argv, output)` pair each tool's
   extraction pass recorded under `audit/queue-captures/`. `xtask audit
   reclassify` replays those bytes through the current parser via
   `mandible_extract::exec::Transcript`, with no `PATH` sweep and zero
   subprocess spawns, recomputing every tool's stratum in parallel.
   [M-21] has the measured cost.
6. `audit/queue.toml` is tracked; `audit/queue-captures/` is not, it is
   bulk, machine-generated content, regenerable locally by re-running
   `xtask audit freeze`.
7. `--tools` lives on `freeze`, since `sample` no longer touches `PATH`
   at all; `sample --seed` names which verdict file a slice merges into,
   not a draw seed.
8. Reclassification updates a tool's reported stratum, never its position
   in the queue.
9. `freeze` issues exactly the probes the old live sweep issued, all
   through `run_inert` (§6); `reclassify` spawns nothing.

**Why.** Before this design, `xtask audit sample` reclassified the whole
`PATH` population on every draw, and because the strata were recomputed
from whatever the parser happened to be on the day, two draws taken apart
in time were stratifying against two different definitions of "ok" and
were not directly comparable. The queue is ordered once and a cursor
advances through it; a draw never depends on which tools any verdict file
has already recorded, which is what keeps successive draws comparable.
Honest caveats: a frozen population drifts from a machine's real
installed tools over time, and `freeze --check` detects drift without
fixing it. A long-unfrozen queue's interleaving reflects its freeze-time
composition, not its current one, a real but much smaller drift than the
staleness this design replaces. Reclassification still reads a tool's
on-disk binary for framework fingerprinting, so it depends on the binary
resolving on `PATH` at the same path, even though it spawns nothing.

**Implemented in.** `xtask/src/audit/`, `xtask/src/queue.rs`.

### 13.1e Family detectors and the calibration precondition

**Decides.** When a detector's fleet-wide count is trustworthy enough to
quote, and what a family label means.

**Rules.**

1. A family detector generalizes one human audit finding across the
   fleet: the audit reads one tool at a time and is slow; a detector asks
   whether the same shape occurs on every `PATH` tool, in seconds.
   `xtask detector` (`xtask/src/detector/`) is the harness they
   register in.
2. A detector's fleet-wide number is not quotable until it has passed
   calibration against the human labels: it must fire on the known-bad
   tools and stay silent on the known-good ones. A detector that has not
   passed this check is measuring itself.
3. `mandible_core::audit::Entry` carries `families`, labels from the
   closed `DEFECT_FAMILIES` set, alongside `families_derived`, an
   `Option<bool>` recording that the labels are a machine reading of the
   reviewer's note and fixture evidence, never the reviewer's own
   classification. A label with no recorded provenance is refused, as is
   a label on a `correct` or `skip` verdict.
4. A family name that turns out to cover more than one shape must be
   split, never detected. Per-family membership and disposition are
   documented in `xtask/src/detector/`, not here.
5. The confusion matrix has five cells, not four: fires-on-bad, misses,
   silence-on-good, false alarms, and fires on a tool judged defective of
   a different family, neither a hit nor a false alarm, since the human
   already said this parse is wrong. Every cell names its tools.
6. Not-evaluable is counted, never dropped: a labelled tool with no
   fixture is listed by name. A detector may legitimately generalize no
   family the labelled set contains (`Detector::family` returns `None`),
   or generalize a family with zero labelled members in the seed
   calibrated against; forcing it onto the nearest family would
   manufacture a matrix nobody verified. Either shape reads as a fourth
   calibration verdict, `NotEvaluable`, never `DoesNotPass`: nothing was
   demonstrated in either direction, so nothing failed.
7. The moment a family's fix lands, its detector's recall on the labelled
   set drops to zero, because those fixtures now parse correctly and the
   labelled set has nothing left to confirm against. What carries the
   weight afterward is the detector's own hand-built tests
   (`Detector::self_checks`, which construct the defective shape
   directly) and `sweep-diff` against a fresh full sweep.
8. `REPAIRED` is a third calibration verdict, reached only when
   calibration has inverted and the detector's self-checks still hold,
   covering both directions: at least one case the detector must fire on
   and at least one it must stay silent on. An empty self-check list is
   refused rather than passing vacuously. `REPAIRED` is a stated claim,
   never a suppression: recall still reads 0%, every missed tool stays
   named, and the self-check block prints on every run, including runs
   that do not reach `REPAIRED`.
9. A ratchet gate asserts the detector alongside the count. Once a family
   is repaired, its fleet count is gated at a literal zero
   (`coverage --check`, `detector::ratchet_at_zero`), never against the
   checked-in scoreboard, which a reintroducing commit could otherwise
   edit to raise its own baseline. The gate requires the same self-check
   evidence `REPAIRED` does and refuses a zero without it.
10. A declared scope exclusion carries a structural predicate, not prose.
    `Scope::known_exclusions` is a closed `Ground` enum, each variant
    carrying a witness token from the tool's own help text plus the
    constant it falls below; the arithmetic is computed from the witness
    and has to agree. Prose survives only as a `note` printed beside the
    generated sentence, never instead of it.
11. Calibration can find a mislabel, and finding one is the mechanism
    working. A false alarm is never waived: it is either a detector bug
    or a label bug, and which one is argued in the commit that resolves
    it, using `xtask audit amend` to correct the label with its reason
    recorded.

**Why.** A detector produces a confident fleet-wide count and nothing
inside that count knows whether the detector fires on the defect it
names, which is exactly where the danger sits. A detector built over a
symptom name rather than a shared shape fires on whatever the author
happened to encode and misses the rest, naming a population no one can
check, the same failure the calibration precondition exists to prevent,
arriving through the label instead of the detector. Two names in this
project's own defect backlog dissolved this way once examined: each
covered several unrelated defects sharing only a symptom, and no detector
was built for either. A third, `block-extent`, turned out to be exactly
one rule shared by two of its three candidate tools, and a detector was
built for those two. A matrix computed over part of the labelled set and
reported as complete is a worse claim than an incomplete one stated as
such, which is why not-evaluable tools stay named rather than dropped.

**Implemented in.** `xtask/src/detector/`, `mandible-core/src/audit.rs`.

### 13.1f Residue ranking: a discovery instrument, deliberately not a metric

**Decides.** How omission, rather than invention, is discovered, and why
its output is never a gate.

**Rules.**

1. `cargo run -p xtask -- residue` (`xtask/src/residue.rs`) is existence's
   complement: existence asks whether everything in the tree is attested
   by the text and catches invention; residue asks what in the text the
   tree never accounted for, and catches omission.
2. It classifies each physical line of a captured `--help` document by
   shape (a flag row, or an indented `name<gutter>description` row) and
   reports the rows no spelling or name in the parsed tree accounts for.
   It replays frozen fixture bytes and spawns nothing.
3. It is not, and must never become, a gate or a quotable number. Nothing
   in `coverage --check` consults it, it appears in no ratchet and no
   `corpus` contract, and a test fails the build if `coverage.rs`,
   `corpus.rs`, or `status.rs` ever calls into it.
4. Its output is a reading queue for a human, who turns a confirmed
   finding into a deterministic, calibrated, ratchet-gated rule the
   ordinary way.

**Why.** A wrong residue candidate costs review time and cannot produce a
wrong parse, because nothing downstream reads it. The moment a residue
count is treated as a measurement, that asymmetry is gone. [M-22] has
what it found the one time it was run over the full audited set,
including a real four-flag gap in a fixture that had been green,
blessed, and contract-gated throughout.

**Implemented in.** `xtask/src/residue.rs`.

### 13.2 Fixed corpus

**Decides.** What a corpus fixture freezes, and what its normative
contract may assert.

**Rules.**

1. A fixture (`corpus/<tool>/<version>/`) freezes both halves of one
   extraction pass: the raw bytes a real probe produced, byte-exact
   (`.gitattributes` marks everything under `corpus/` `-text`, so Git's
   own line-ending normalization can never quietly alter a capture), and
   the `CommandNode` tree the real pipeline produces from those bytes
   today, replayed with zero subprocesses through the same `Transcript`
   seam §13.1c and §13.1d use.
2. A fixture is filed by tool and version only, never by tier.
   `corpus/README.md` has the full layout and the `meta.toml` contract: a
   descriptive half (`expected.snap`, rewritten wholesale by `--bless`)
   and a normative half (`[contract]`, weakened only by an explicit,
   reviewed edit).
3. `[contract]` can state a negative as well as a positive:
   `must_not_contain_flags` asserts that a spelling (a matched long name,
   short flag, or bare word) is absent from the root, guarding against
   invention the same way `must_contain_flags` guards against omission. A
   tree with no root satisfies it vacuously and is not reported, so a
   missing tree cannot pass by accident in the one gate whose authority
   depends on never doing that.
4. `verdict_scope` records which dimensions of the tree a human actually
   looked at before blessing it, some subset of `"flags"`,
   `"subcommands"`, `"descriptions"`, `"usage"`. Absent means no scope
   was claimed, never every scope.
5. Strict xfail: an `[xfail]` fixture whose snapshot and every
   `[contract]` field now pass fails the run rather than passing quietly.
   Both directions are checked on every run, not only "did it get
   fixed": a fixture claiming to be broken while every check passes is
   as much a bug as an unmarked regression, and a promoted fixture's
   contract is strengthened, not merely unmarked, when the fix's own
   evidence supports a stronger claim.

**Why.** Snapshotting only the tree is not enough: an IR-only snapshot
can only assert "the tree once looked like this," with nothing to
re-derive from after a tool version bump or a grammar rewrite. A bless
freezes every field whether or not a human read it, so treating silence
as "everything verified" would let the same overclaim that cost this
project a fixture (`lsof`) survive by omission. A fixture marked broken
that stops being broken means the bug looks fixed while the label still
says otherwise, and the run demands the label be removed. Current scale
and provenance are in [M-22].

**Implemented in.** `xtask/src/corpus/`, `corpus/README.md`.

### 13.3 Required test classes

**Decides.** Which test classes every tier and every rendering change
must carry.

**Rules.**

1. Real-argv tests: every tier needs at least one test that exercises the
   actual argv construction, not just the parser behind it.
2. Execution-policy tests (§6): a shim binary logs argv/env; any
   invocation outside the allowlist fails the suite.
3. Sanitization tests: ANSI, C0, backspace-overstrike, tabs, embedded
   newlines, CJK/emoji width, and a 10 MB pathological string.
4. Render tests against `ratatui::backend::TestBackend`, asserting that
   border cells stay intact for adversarial description text at several
   widths and scroll offsets.
5. Fuzzing the Tier B grammar (`cargo-fuzz`), since it consumes untrusted
   text.
6. Merge property tests: merge is associative over authority; a `None`
   never displaces a `Some`; alias pairing is idempotent.
7. The workspace runs under `cargo nextest run --workspace` in CI, never
   `cargo test --workspace` piped into a text-processing tool. Nextest
   cannot run doctests, so CI runs a separate `cargo test --doc
   --workspace` step to cover them.

**Why.** A prior cobra implementation omitted the literal `__complete`
from its argv and was silently dead in the real pipeline, because its
unit tests injected a mock probe that bypassed argv construction
entirely, which is why every tier needs a real-argv test. Human-format
test output must never be parsed by anyone for any reason: a `grep -c
FAILED` against `cargo test`'s output once false-positived on test data
that happened to contain the literal word "FAIL." `cargo nextest run`
reports a real exit code and can emit `--message-format libtest-json`
when a structured result is needed.

**Implemented in.** `mandible-tui/tests/`, `mandible-extract/tests/`,
`mandible-core/src/merge.rs`.

### 13.4 The detect-to-fix loop, end to end

**Decides.** How the five testing instruments in §13.1 to §13.2 compose
into one loop from a defect found to a regression prevented.

**Rules.**

1. Corpus fixtures (§13.2), per-document: frozen bytes plus the tree they
   should produce; `cargo xtask corpus` catches a regression on one tool
   someone already looked at, with zero subprocesses.
2. Sweep-diff (`xtask sweep-diff`), fleet-wide: a semantic diff between
   two full-`PATH` scoreboards, gains and losses always reported as two
   separate totals, never netted. It answers whether a fix broke anything
   else, and is non-blocking by design: it always exits 0, and there is
   no flag to wire it to a nonzero exit by accident.
3. Oracles, existence and misattribution (§13.1), fleet-wide
   self-consistency checks. Neither compares against a tool's real
   behavior; both re-examine text the pipeline already captured.
4. Audit (§13.1c), sampled, and the only instrument in this list that
   touches truth: a human reads a tool's own raw `--help` text beside the
   parsed tree.
5. Family detectors and calibration (§13.1e) generalize one human finding
   across the fleet, quotable only once calibrated against the audit's
   own labelled verdicts.
6. The loop: an audit finding gets a family label, derived from the
   reviewer's note and the fixture. A detector generalizes that label's
   shape across the fleet. The detector is calibrated against the
   labelled verdicts. Only once calibrated does its fleet-wide count
   become quotable. The count motivates a grammar fix. The fix flips the
   family's `[xfail]` fixtures to passing, which strict xfail reads as a
   demand to promote them. Sweep-diff proves the fix broke nothing else.
   The detector's fleet count is ratchet-gated at zero going forward, so
   a future regression in that family is visible the moment the count
   leaves zero.
7. `xtask audit contribute` (CONTRIBUTING.md §2) feeds the audit instrument
   from a contributor's own machine. It draws tool NAMES off `PATH` first,
   excluding already-audited tools, with zero probes; only the drawn
   sample is then probed and classified. Strata are computed from that
   same probe, after the draw, since nothing can be stratified before
   anything is probed. This is a bounded, named-list probe, the same risk
   class as `--tools` and `spot-audit`, so it runs without namespace
   containment. `AuditMeta::platform` and `AuditMeta::containment` record
   the machine and containment posture each submitted file was captured
   under, printed in its report header, so a reader can weigh a submitted
   verdict knowing where it came from (issue #102 item 3).

**Why.** Summing gains and losses hides exactly the losses that
motivated building sweep-diff in the first place, which is why the two
totals are always reported separately. [M-21] has a worked example,
start to finish.

**Implemented in.** `xtask/src/coverage/`, `xtask/src/audit/`,
`xtask/src/detector/`, `xtask/src/corpus/`, `xtask/src/audit_contribute.rs`.

---

## 14. Dependency table

**Decides.** This section is the authority on every third-party crate and
data source mandible depends on, and the license or measurement behind each
choice.

**Rules.**

| Purpose | Crate | License | Notes |
|---|---|---|---|
| TUI framework | `ratatui` | MIT | `crossterm` backend; mouse support |
| Display width | `unicode-width` | MIT/Apache-2.0 | Required for correct truncation (§9) |
| Edit distance | `strsim` | MIT | Closest name for the search suggestion (§10) |
| mandible's own CLI | `clap` + `clap_complete` | MIT/Apache-2.0 | `--completions <shell>` emits a real completion script, which Tier C then parses — mandible parsing itself |
| Help-text grammar | `winnow` | MIT | Preferred over `pest` for error recovery |
| Completion script AST | `brush-parser` | MIT | **Replaces `conch-parser`**, which is unmaintained and emits a future-incompat rejection warning today [M-9]. Avoid `yash-syntax` (GPLv3). |
| Man page AST | *(none — hand-written)* | — | **No `bindgen`/vendored mandoc.** Revision 2 specified `libmandoc` via FFI; superseded, because it is not a system library on Linux [M-6] and `#![forbid(unsafe_code)]` rules out the FFI regardless. §7 Tier D is a pure-Rust subset parser over `.TP`/`.IP` + `.B` and `.It Fl` [M-14]. |
| Parallelism | `rayon` | MIT/Apache-2.0 | Bounded pool for background subtree warming |
| Paths | `directories` | MIT/Apache-2.0 | Resolves the per-OS config directory for user overrides |
| Serialization | `serde`, `serde_json`, `serde_yaml` | MIT/Apache-2.0 | The IR, and the corpus snapshots `xtask corpus --bless` writes |
| Errors | `thiserror` (libs), `anyhow` (binary) | MIT/Apache-2.0 | |
| Logging | `tracing` + `tracing-subscriber` | MIT | Behind `MANDIBLE_LOG`; never writes to the TUI's terminal |
| Clipboard | `arboard` | MIT/Apache-2.0 | For `y`; degrade to OSC-52 when unavailable |
| Testing | `insta`, `proptest`, `cargo-fuzz` | MIT/Apache-2.0 | Snapshots, properties, grammar fuzzing |

**Data dependencies: none.** Revision 3 removed the only third-party data
this repository ever vendored, and nothing has replaced it. Should vendoring
ever be reproposed, the obligation is to verify the current license text at
vendor time, record the source commit, and carry an entry in `NOTICE`. The
reasoning for the removal is in §7 under "Tier A — REMOVED" and in `NOTICE`
under "Formerly vendored".

**Why.** Each crate row's Notes column carries the reason for that crate over
an alternative, cited to a measurement where one exists. Vendored data would
carry the larger legal exposure of the two, since its license terms are set by
a third party mandible does not control. That is why the table names the
obligation even while there is no data to apply it to.

**Implemented in.** `Cargo.toml`; `NOTICE`.

---

## 15. Packaging & distribution

**Decides.** This section is the authority on how mandible is laid out,
built, and installed as an open-source repo, a `cargo install`, and a distro
package, with no rework between the three.

**Rules.**

**Repository layout.**

```
LICENSE-MIT        }
LICENSE-APACHE     } dual-licensed MIT OR Apache-2.0 — the Rust ecosystem standard
NOTICE             Third-party data attribution (§14) — required, not optional
README.md          What it is, install, a screenshot, the honest coverage story
CONTRIBUTING.md    Including the §1 invariant, stated prominently
CHANGELOG.md       Keep-a-changelog format
docs/design.md     This document
docs/instruments.md What each xtask instrument measures, and how to retire it
.github/workflows/ ci.yml (fmt, clippy -D warnings, test, coverage-harness diff),
                   release.yml (tagged cross-platform binaries),
                   shape.yml (size, comment shape, narrative prose)
xtask/             the measuring instruments (docs/instruments.md)
packaging/         copr/, homebrew/, mandible.1 (man page for mandible itself)
mandible/shell/    the --shell-init snippets, mandible.bash and mandible.zsh
```

Every crate carries `description`, `license`, `repository`, `readme`,
`keywords`, `categories`, and `rust-version` (MSRV, tested in CI). Internal
crates that are not independently useful are published anyway, since a
workspace cannot be `cargo install`ed otherwise, so their descriptions must
state the relationship to the rest of the workspace.

**Distro packaging constraints:**

- Vendored data must be reproducible from a script with a recorded source
  commit, so a distro maintainer can trace where the shipped bytes came from.
- Default features must build with no network and no C toolchain. Tier D is
  opt-in for this reason.
- Ship completions for mandible itself and `packaging/mandible.1`, installed
  to the standard paths per shell. zsh's path differs by distro: Debian
  carries `vendor-completions`, Fedora `site-functions`. Every channel
  generates them from the built binary's own `--completions <shell>`, so
  there is one generator and no packaging path can install a file the shell
  will not find.
- Every argument that names a tool, the `TOOL` positional, `--doctor`'s
  value, and `--report`'s value, completes to the command names on `$PATH`,
  never to filenames, since each one is a program mandible is about to run
  `--help` on. `SUBCOMMAND` words after `TOOL` are names inside one tool's
  tree and are not completed this way.
- The shell integration for §2's `--print-selection` binding ships the same
  way and installs to no path at all. `mandible --shell-init <shell>` prints
  it, from a snippet compiled into the binary (`mandible/shell/`, inside the
  crate root so the published package carries it), and the user opts in with
  `eval "$(mandible --shell-init bash)"` in their rc file. The one-generator
  rule applies for the same reason it does to completions, but the install
  half does not, since no shell auto-loads a key binding the way it
  auto-loads completions.
- `cargo-deb` and `cargo-generate-rpm` metadata live in `mandible/Cargo.toml`.
- Respect `$XDG_CACHE_HOME`/`$XDG_CONFIG_HOME`; never write outside them.

**Why.** A workspace with unpublishable internal crates cannot be `cargo
install`ed, which is why every crate publishes with metadata even when
nobody depends on it directly. A package installing `Ctrl-X m` for every
user of a shared machine would take a key nobody asked it to give up, which
is why the shell-init snippet is opt-in only and never auto-installed the
way completions are.

**Implemented in.** `packaging/mandible.1`; `.github/workflows/ci.yml`;
`.github/workflows/release.yml`; `mandible/shell/mandible.bash`;
`mandible/shell/mandible.zsh`; `mandible/Cargo.toml`; `mandible/src/cli.rs`;
`mandible/src/shell_init.rs`; `mandible-core/src/config/`.

---

## 16. Open risks & honest caveats

**Decides.** This section is the authority on known open risks and on
maintainer rulings that resolved a design tension, recorded here so neither
is re-litigated.

### Maintainer decisions, recorded so they are not re-litigated

**A tool that returns its root help for every subcommand is shown as-is
(2026-08-12). Superseded by the 2026-09-04 ruling below on a node whose
help repeats an ancestor's.** After [M-19], every `systemctl` subcommand's
verbatim pane shows the same root help, because `systemctl <verb> --help`
genuinely returns it. A special-case message ("this tool returns its root help for every
subcommand") was proposed and **declined**: if that is how the tool behaves,
showing it is honest, and a reader seeing identical text across 18 subcommands
can draw the conclusion without being told. **Do not re-propose.** The one
residual is that each degraded node keeps its own copy of that text instead of
sharing one, which is a memory cost rather than a correctness one, and does not
justify a special case either. The 2026-09-04 ruling reverses the declined
half: such a node now carries a notice line and shows no repeated text, so
the residual copy is gone as well. The reasoning here survives as the record
of why the earlier answer was no.

**Error codes are not an entity kind (2026-09-03).** Asked "within 'nice' I
noticed another IR type candidates which is error codes. should we even bother
with that?", the maintainer decided error codes stay in section text and never
become their own entity kind.

**Enrichment by authority merge is off by default (2026-08-11).** Shown a
mockup of `git restore` with man prose merged into its 16 already-parsed
flags, the maintainer judged it "nice to have, but kind of defeats the
cleanliness, maybe as an opt-in later." This resolved a contradiction inside
this document rather than demoting an agreed plan: §7 Tier D described prose
backfill as enrichment via authority merge, while [M-14] specified it fires
only as a zero-confidence fallback, which never touches a tool that already
parsed. [M-14]'s reading wins. A tool whose only good documentation is a man
page stays shallow in the tree, and that is a stated limit rather than a bug
to chase.

**A production in a command slot lists commands, and `<command> help`
may be asked (2026-11-04).** The maintainer approved two steps for iproute2's
`ip [ OPTIONS ] OBJECT { COMMAND | help }` with `where OBJECT := { address |
link | ... }`. First, the words of a `NAME := { a | b }` production whose name
stands in a usage form's command position are that node's commands (existing
kind, in the production's order, no descriptions invented), and the name is
not an operand; a list without `|` (`{ ctrl etc }`) is not read. The braced
lowercase list after a flag inside a production is that flag's values. Second,
rule 2f lets mandible run `<command> help` for such a command when its
`--help` answer gave nothing, only when the parent's usage form shows `help`
in the slot after the placeholder. Rule 2e's filter is unchanged. Docs/shapes.md
S-258.

**Legends describe their placeholder; verbs nest one level; an optional
verb is still a verb (2026-11-05).** The maintainer approved, from before
and after screens of `ip macsec`, `ip l2tp`, `bridge fdb`, `tc`, `devlink`
and `genl`: each `NAME := text` legend line on a command page describes the
placeholder it names, without the `:=`, and a `{ a | b }` list of plain
lowercase words is its values; the verb reading of a multi-form usage block
applies once more inside a verb whose forms each continue with a fixed word
(`ip l2tp del tunnel`, `del session`); a form whose verb is optional
(`bridge fdb [ show ... ]`) names it when every other form opens with one;
a new dash word separates flags in a production row even without a `|`; and
`OBJECT [help]` shows `help` as the help word, not an operand. Docs/shapes.md
S-258.

**Alternation values are choices, drawn once (2026-11-02).** The maintainer
ruled that a value written only as alternatives (`y|n`, `[none|zlib]`,
`{auto|manual}`) is the entity's `choices`, that the row shows a muted `{…}`
where a name would be, and that the values appear once, on the `values:`
line, which moves up into the description column when the row has no
description. Positionals follow the same rules as flags, but only a braced
name counts. A capitalised word makes the spec a placeholder, and no member
count is required. A list of five or more words with one of them lowercase is
the exception: its capitalised words are names (elfedit's `--input-osabi`).
Docs/shapes.md
S-253, S-292.

**Small terminals answer three questions and nothing else (2026-10-22).**
Every size-dependent behaviour answers one of SCREEN (do two panes fit),
ROOM (does a description get 20 columns) or USER CHOICE (`w`), recorded
with its numbers in §9.4: stacking below 50 columns, the too-small screen
under 30×10, the 20-column room, the 4-column man-layout description indent.
The 28-column floor that squeezed a description column is gone: below 20
columns of room a section becomes a man page. `[ui] horizontal_scroll` stays;
§9.5 makes it the starting wrap state of both views. A flag description is
never cut with `…`.

**Settings live in the pop-up and in one config file (2026-10-29).** The
maintainer ruled that `config.toml` has the keys of §9.5, that the `?` pop-up
gets a settings tab that writes them, and that `horizontal_scroll` is one key
for both views. The raw view therefore starts folded to the pane instead of
scrolling. A theme is a value that yields the palette, and `none` is the only
one so far. There is no search-mode setting and no key-binding setting.

**USAGE soft-wraps at the pane width instead of scrolling horizontally
(2026-09-03).** Shown `mandible sg_luns`, the maintainer asked "should we
leave as original? or should we not let usage line go out of view in parse
mode?". §9 rule 9
named a node's USAGE synopsis as preformatted, tool-author layout, on the
same footing as the raw `--help` view. That footing does not hold: the
parser joins a usage that wrapped over several physical lines in the
tool's own output into one logical line, so the rendered USAGE line is
mandible's own reconstruction, not the author's layout. `sg_luns` wraps
its usage over three physical lines plus an `or` alternative over two
more, and the parser joins each into one line before mandible ever draws
it. The raw `--help` view and the `unparsed` fallback keep their existing
horizontal scroll; only USAGE moved.

**A glued optional-group value keeps its source spelling (2026-09-04).**
Shown `mandible vim.basic`, the maintainer asked "is this parse correct:
original = '-V[N][fname]', got parsed into '-V[N fname]'?". It is not. A
value spec written as two or more glued optional groups renders as its own
source spelling, so `-V[N][fname]` renders `[N][fname]`. Folding the groups
into one space-joined name keeps the words and loses the bracket structure.
The fixture is `corpus/vim.basic/audit-seed4`.

**Short spellings before long ones, decided (2026-09-04).** The maintainer
ruled: "displaying long before short breaks the alignment and eyes cant
reliably track flags. so always shorts first and then longs. this does not
lose authors intent." The rule: the renderer shows short spellings first
and long ones after, always. The IR keeps source order. Display-side only.

**A node whose help repeats an ancestor's renders parsed, not repeated
(2026-09-04).** The maintainer ruled: "ok then both options it is." The
rule: a node whose selected help text is byte-identical to an ancestor's,
the case the [M-19] guard already detects, renders parsed and not
repeated. It shows its description from the parent's own row, one notice
line saying that this command prints the same help as its parent and that
`t` shows it, and its accepted-modifier list when the parent's row carried
one. It shows no usage, no children and no flags. The `t` key keeps the
live verbatim view. The rule holds whether or not modifiers exist. The
source spelling `r[ab][f][u]` stays as the display name in the commands
pane. The maintainer also asked whether usage propagates to such a node:
it does not, since the node has no usage of its own and the notice
replaces it. **Implemented in:** the new `same-as-ancestor` degradation
step, §7 Tier B rule 5.4; the IR fields `CommandNode::same_as_ancestor`,
`accepted_modifiers`, `display_name` (§4, `mandible-core/src/node.rs`); the
command-table row shape in `mandible-extract/src/help_text/sections/emit.rs`
(`accepted_modifiers_from_row`); and the detail pane's
`render_same_as_ancestor` (`mandible-tui/src/render/detail_pane/mod.rs`),
with the commands pane reading `display_name` in
`mandible-tui/src/render/tree_pane.rs`. Fixture:
`corpus/ar/audit-seed2`.

A command that is not the tool's root, is not a repeat of an ancestor's help,
has finished loading and holds no description, usage, entity, example or
subcommand gets one notice line under its summary, in the warning style (`No further help
was read for this command. Press t to see what it printed.`). Finished means
its fill completed, failed or not, or it came back filled; a node still
loading, or never queued past the warming cap, gets no notice. Corpus screens
count only nodes the fixture probed. Implemented in
`mandible-tui/src/render/detail_pane/bare.rs`.

A page whose help probe was stopped at the time limit (§6 rule 4) gets, in
the same place and with the same wrapping, also in the warning style, `Reading this
command's help took longer than 30 seconds, so it was stopped. Press r to try
again with more time.` (`mandible_core::notice::TIMED_OUT_NOTICE`). A page
carries one notice: the repeated-parent notice first, then the timed-out one,
then the empty one, then the reading one. A node being read again shows none
until the result lands. Problem notices (the timed-out and the empty one)
are drawn in the warning style, bold under `NO_COLOR` or theme `none`.
Status notices (the repeated-parent and the reading one) keep the plain style.

The verbatim view of a name that §6 rule 0 refuses does not run it. Its
header reads `verbatim — output of `<tool> --help``, and the body opens
with two lines in the warning style: `"<name>" was not run: mandible only
runs names that <tool>'s help lists under a heading.`, then, when the
tool's own root help was read, a blank row and `Showing <tool> --help
instead:`, a blank row and that help in the tool's own style. `<name>` is
the refused words joined by spaces. The text is built and recognised by
`mandible_core::notice`.

A page whose command is queued or running with no earlier result, and that
holds nothing past its summary, gets `Reading this command's help…`
(`mandible_core::notice::READING_NOTICE`) in the same place and style. The
startup root shows it too. A re-read shows the old page without it. The
verbatim view shows the same text while its fetch is waiting.

**A snap launcher can fail before the target program ever runs
(2026-09-04).** `lxd.check-kernel`'s `--help` reached a snap launcher,
which hands `--help` to the wrapped application instead of reading it
itself. The capture failed inside snap before anything ran: snap exited 46
because it could not create `/root/snap` under the scrubbed `HOME`, and
could not open `/proc/<pid>/cgroup` inside the unshare. Nothing ran and
nothing was written. This is the [M-11] class, "`--help` is not reliably
read-only," one step earlier: the launcher itself failed, not the target.
The verdict "wrong" stands, since the screen showed an error dump. No
parser change follows. Snap launchers are a hazard class worth naming.

**busybox is skipped indefinitely (2026-09-05).** The maintainer ruled:
"we should skip busybox indefinitely, since it's too large, and feels
like redo of things we already did." No busybox fixture, no busybox
family, and no busybox count follow from this decision.

**The ragged-command-table fix ships below the five-tool bar
(2026-09-06).** `AGENTS.md` §3.1 sets five tools fleet-wide as the bar a
new parser heuristic must clear. `scan_ragged_command_row` and
`scan_ragged_command_run` (docs/shapes.md S-103, S-104) move two: pnpm
itself and fail2ban-client. The maintainer ruled it ships anyway, as a
recorded exception, since the alternative is dropping pnpm's whole root
command table and inventing two commands from wrapped text. Both
families are ratcheted at zero fleet-wide the same way a repaired family
above the bar is.

**The glued interior-uppercase repair ships below the five-tool bar
(2026-09-06).** `shares_lowercase_prefix_with_sibling` (docs/shapes.md
S-139) moves two tools, mksquashfs and sqfstar, ten flags each, with zero
losses on a full-`PATH` sweep. It ships as a recorded exception on the
same grounds the ragged-command-table fix did. The maintainer named the
defect from a rendered screen, where ten rows read `-n` valued `oI`
instead of `-noI`. The gcc and clang glued-value convention stays
byte-identical, which is the whole safety argument for the
discriminator.

**The hidden-flag toggle is removed (2026-09-07).** The maintainer ruled it
"unnecessary, useless surface to maintain." Nothing but the user-override
tier ever set `Entity::hidden` or `CommandNode::hidden`, so both fields, the
`.` key, and `App::show_hidden` are gone rather than kept dark. A deprecated
flag now always renders with its `(deprecated)` tag, the same as it did
while the toggle was on. `docs/shapes.md` carries no entry, since removing a
control is not a parser family.
**The lowdown bullet-row fix ships with zero measured fleet tools
(2026-09-07).** `rewrite_lowdown_bullets` (docs/shapes.md S-143, S-144,
issue #138) has no fleet member on this box: no nix, no Lix, and no
other lowdown-rendered tool is on `PATH`. It ships anyway, the way the caffeinate fix
shipped at zero measured tools, gated on three conditions
holding together: the fixture promotes out of `[xfail]` with every
subcommand and flag verified by hand against the raw capture, a
full-`PATH` sweep-diff shows zero flag and subcommand losses, and the
five named control tools' rendered screens stay byte-identical. Both
detectors are ratcheted at zero fleet-wide the same way a repaired
family above the bar is.
**A same-spelling merge unions its value names, a maintainer-absent default
(2026-09-07).** `lvcreate`'s `--type` reaches one merge bucket once per
lvm2 invocation form, each form naming a different literal value
(`linear`, `striped`, the choices `raid1`/`mirror`). `merge_entity_bucket`
used to pick one form's name by authority, so the rendered row showed
`--type linear` beside `raid1`/`mirror`'s own choices, dropping every
other form's name. Taken without the maintainer present: the merge now unions every distinct value
name across the bucket, in first-appearance order, joined the same way
`choices` already joins for display (`--type linear, striped, raid10,
snapshot, thin`). The alternative considered and not taken is one
rendered row per distinct value spec, matching `split_disagreeing_rows`'s
own treatment of a value-kind or description disagreement (docs/shapes.md
S-102) — declined because a union keeps every same-spelling flag on the
row a reader expects it on, while a per-form split would multiply
`--type` into seven rows for one spelling. Fixture: `corpus/lvcreate/
2.03.16`. Docs/shapes.md S-147. Superseded for rows from one document by
"Rows of one document are different rows" (2026-10-04) below.
**The numbered-variadic-tail fix ships below the five-tool bar
(2026-09-12).** `numbered-variadic-usage-tail` (docs/shapes.md S-136)
moves 3 tools, apt-sortpkgs, apt-extracttemplates and apt-mark, with zero
losses on a full-`PATH` sweep. It ships as a recorded exception on the
same grounds the ragged-command-table and glued-interior-uppercase fixes
did, named by the maintainer in issue #141 after the shape was handed to
a contributor and the claim lapsed. Taken without the maintainer present:
issue #141 itself names the
fixture, the detector and the function to change, so the exception is
read from that issue rather than decided fresh. The detector is ratcheted
at zero fleet-wide the same way a repaired family above the bar is.

**An optional value renders as its bracketed name, and the `=` is not lost
(2026-09-13).** Asked of `mandible ls`, "see if it's correct to parse the `=`
out of the `[=WHEN]` placeholder", the answer is that nothing is parsed out.
`Entity::spelling` (`mandible-core/src/entity.rs`) renders an optional value as
`[=VALUE]`, so `--color[=WHEN]` is what search matches and what `y` copies. The
flag table keeps the spelling and the value in separate columns, so the value
column shows `[WHEN]` alone, which satisfies S-097's ruling that a value name
keeps its bracket-preserved source spelling. The earlier case the maintainer
remembered is S-097's own `-V[N][fname]`, ruled 2026-09-04, and this follows it.
Taken without the maintainer present: gluing the `=` onto the spelling column
would move every optional-value row fleet-wide, including the named control
tools `git` and `tar`, to restore one character that the IR already carries.
`fdisk`'s `--lock[=<mode>]` is the same shape and the same answer.

**An optional value records its joiner and draws the brackets around it
(2026-10-24).** The maintainer ruled that the brackets of an optional value
enclose exactly what may be left out, so the `=` and the glue belong inside
them, and that the value is no longer drawn in a column of its own. This
supersedes the ruling above. `Entity::optional_join` records `Equals`, `Glued`
or `Separate` from the flag's own row, and §9.3 rule 6 draws `--color[=WHEN]`,
`-O[N]` and `--foo [FOO]`. A required value is unchanged. A row that writes
`--log=[PATH]` is the optional value `PATH` joined by `=`, where it used to be
a required value named `[PATH]`.

**A required value records how it joins its flag (2026-11-04).** The maintainer
extended the joiner record to required values, so a value written straight
onto its flag draws that way: `Entity::optional_join` is `Glued` for
`-Z<type>`, `-z#`, `+<cmd>`, `-D<name>=<value>` and `-splash:<imagepath>`, and
§9.3 rule 6 draws no space between the spellings and the value. The glued
spelling is drawn last of the row's spellings, the value on it
(`-c, +<cmd>`). Only a value opening with `<`, `#` or `:` is recorded, since a
word may be the rest of the flag's name. `--color=[WHEN]` records
`EqualsThenBracket` and draws as written, where `--color[=WHEN]` stays `Equals`.
A required value after `=` or a space is unchanged.

**A required value draws with the joiner its row writes (2026-11-10).** The
maintainer ruled that a required value written after `=` draws after `=`:
`Entity::optional_join` is `Equals` for it, and §9.3 rule 6 draws
`--suffix=SUFFIX`. This supersedes the last sentence of the ruling above. A
value written after a space is unchanged.

**A mixed bracket-and-angle glued value spec ships below the five-tool bar
(2026-09-12).** `glued-bracket-angle-run` (docs/shapes.md S-158) has a
raw-shape count of 1 tool (`rustc`), maintainer-named from the seed 7 audit.
Ships anyway: the fix moved 11 tools once measured tree-wide (`rustc`,
`dpkg`, `dpkg-statoverride`, `java`, `jlink`, `jdeps`, `jpackage`,
`gp-collect-app`, `lto-dump`, `lto-dump-13`), with 0 flag-count and 0
subcommand-count losses on a full-`PATH` sweep-diff of 2269 tools, alongside
S-157's own sweep.

**An S-167 node shows its full word, never the bracketed spelling
(2026-09-13).** Shown `mandible lldb-server` with its three commands
rendered `v[ersion]`, `g[dbserver]`, `p[latform]`, the maintainer rejected
keeping the source spelling as the display name. The rule: the node's name
and displayed form are both the full word (`gdbserver`), and the row's own
short prefix (`g`) is kept as `CommandNode::aliases` instead, the IR's
existing alias slot (§4.5). `display_name` is no longer set for this
shape. A new, narrower attestation bit, `CommandNode::abbrev_probe_attested`
/ `NodeHints::abbrev_probe_attested`, is set only by this recognizer and
admits the node to §6 rule 0's probe gate on its own, without touching
`heading_attested`'s own meaning or admitting `invocation_attested` in
general. A live `mandible` run now probes each child with its own full
word (`lldb-server gdbserver --help`) and fills its own flags; rule 0's
thirteen-program list is checked first and wins unconditionally, proved by
`mandible-extract/tests/exec_policy.rs`'s
`abbrev_probe_attested_word_is_probed_even_though_not_heading_attested` and
`rule_0_still_refuses_an_abbrev_probe_attested_word_naming_a_never_probe_tool`.
Measured on this box: `lldb-server 'g[dbserver]' --help` answers
byte-identical to `lldb-server gdbserver --help`, since lldb-server
matches a subcommand by prefix. The bracketed form is not refused here,
but the full word is still the right argv, since it is the word a user
would type and the bracket characters have no business in argv. Fixture:
`corpus/lldb-server/18.1.3`, a frozen-bytes capture with no subprocess, so
it shows the repaired root parse but not the probe-filled children a live
run produces. Docs/shapes.md S-167.

**Rule 7 gets one narrow reconstruction for S-167 (2026-09-13).** S-167's
own node names (`gdbserver`, `version`, `platform`, unchanged since the
shape first shipped) never occur as a contiguous substring of
`lldb-server`'s raw text, only `g[dbserver]` etc. do, confirmed directly:
`lldb-server --help | grep -c gdbserver` is 0 on this box. A full-`PATH`
sweep found `existence_fabrication_tools` at 56 on the pre-S-167 baseline
and 58 once S-167 shipped, the two lldb-server binaries each newly
reporting 3 fabrications. This predates the display fix directly above;
naming these nodes by the full word, not the gate widening, is what rule 7
never accounted for. The ruling: a
subcommand name also satisfies rule 7 when it is a raw token with its
bracket characters deleted and nothing else changed, no character added,
none reordered, no case changed. `mandible-extract::help_text::
reconstruct_abbrev_word` computes it, re-exported for
`xtask/src/existence.rs::tool_name_prefixed_row_words`, which inserts the
reconstructed name alongside its existing modifier-stripped candidate at
the same already-attested command-list position; the position requirement
itself is untouched, widened only to also recognize that position under
the tool's own full-path spelling (`/usr/bin/lldb-server`), the real
shape a live probe actually captures and the same spelling S-167's own row
parser already tolerated, which the position check had not. A break-it
check disabled the reconstruction and confirmed four tests turn red:
`tool_name_prefixed_row_words_attests_the_bracket_deleted_reconstruction`,
`tool_name_prefixed_row_words_attests_the_reconstruction_under_a_full_
path_spelling`, `detect_does_not_flag_lldb_servers_real_abbreviated_
subcommands`, and `detect_still_flags_a_name_that_is_not_a_bracket_
deletion_of_anything`, the last of which also pins the negative case, a
genuinely fabricated name sitting in the same row is still caught.
Re-measured with `xtask coverage --tools lldb-server,lldb-server-18`
against the real installed binaries: `existence_fabrication_tools` reads
0 and `exist` reads 0 for both. Docs/shapes.md S-167.

**`memhog`'s whole screen was wrong or lost, S-177's own positional
recovery ships below the five-tool bar, S-176's own value-name rule
does not (2026-09-13).** Maintainer, after looking at mandible's screen
for the tool: "yeah this one needs full revision". `memhog --help` has
no blank line anywhere and no `usage:` label; every one of its five raw
lines was wrong or lost before the fix (docs/shapes.md S-165, S-176,
S-177). S-176's own rule — a single-dash table row's real value comes
from the tool's own usage line, never a guess at the row's own text —
was first measured at 1 tool (`memhog` alone) and revised once a
full-`PATH` sweep on an earlier version of the rule found it threw away
genuine values on `host` (`-c`/`-N`/`-t`/`-W`/`-R`/`-m`/`-p`) that a
narrower usage-line reading now recovers correctly; the revised rule
reads tree-level at 5 tools (`memhog`, `host`, `kpartx`, `numastat`,
`savelog`), clearing the bar. S-177's own positional-flattening rule
stays at 1 tool, `memhog`, below the bar; a raw-text grep over
`audit/queue-captures/*/0.std*` reads 48 tools for its own row shape, an
explicit upper bound on the raw text rather than a tree-level count.
Both ship: `corpus/memhog/2.0.18` and `corpus/host/9.18.39` promote out
of (or never enter) `[xfail]`, every contract field they name passes,
and the corpus sweep and named controls stay byte-identical.

**Probe scratch lives under the home directory (2026-10-12, maintainer-approved).**
Scratch directories were made under `$TMPDIR` or `/tmp`. A tool that
searches upward from its working directory for project files then ran a
file another local user planted there: `pnpm start --help` runs the nearest
`package.json`'s `start` script. The root is now `$HOME/.cache/mandible`
with no fallback and no `TMPDIR` or `XDG_CACHE_HOME` lookup (§6 rule 8).
Files the user owns above `~/.cache` stay reachable; that limit is recorded
there.

### Deferred, with the reason each is not simply undone

**Sub-case (b) of the `-h` fallback is unmeasured and must stay that way until
it is measured on disposable infrastructure.** Sending `-h` to a *root* whose
own `--help` is man-shaped is unknown territory, distinct from the shipped
sub-case (a), where a well-behaved root's subcommands detour to man pages.
Six such roots are known. The measurement belongs on an ephemeral CI runner
inside a PID or user namespace under full §6 containment, instrumented on both
sides for files written, children spawned, exit code and wall time, and
recorded as a new `[M-n]` with method. **Never on a development machine.** The
standing posture is that an unmeasured argv broadening is refused: the burden
is on the measurement, not on the objection. Two hardenings ship with the
feature whatever its final scope, namely that `-h` output must itself pass
help-shape validation before being consumed, and that the exec-policy shim
suite covers both halves, the fallback being attempted for a permitted shim
and refused for a `pkill`-shaped one even when that shim's `--help` is
man-shaped.

**Resolved: `xtask audit sample` no longer reclassifies the whole `PATH` on
every draw.** `xtask audit freeze` now snapshots the tool list and its
classification once, into a shuffle-stratified queue, and `xtask audit
sample` just advances that queue's cursor — see §13.1d for the full design,
the storage decision, and the honest caveats a frozen population still
carries (population drift, and reclassification updating a stratum without
re-shuffling the queue's order).

**The invariant table in `AGENTS.md` is due a prune.** Its own maintenance
policy prefers making a mistake impossible over documenting it, and every
parser-lesson row that now exists as a corpus fixture should be deleted in the
same change that lands the fixture. The exec-policy rows stay, since shim
tests enforce them and the rows record why, though each is worth checking:
where the shim test's own comment carries the reasoning, the row can go too.

**The five-tool bar is evidence of recurrence, not a gate (2026-10-02).**
The bar in `AGENTS.md` §3.1 exists to show that a shape repeats across tools
and is not one tool's quirk. Applied as a gate, it sent general fixes to the
`[xfail]` backlog instead of shipping them. A general rule that moves fewer
than five tools now ships when four fences hold: a full-`PATH` sweep-diff
with zero losses, the nine control tools byte-identical, a green corpus, and
every moved tool read against its raw help. The pull request states the tool
count. The rule must still be general. A tool-name-keyed rule stays
forbidden by §1. This supersedes the per-fix below-bar exceptions above.

**`help <word>` is a probe shape for words the same help attests (2026-10-04, maintainer-approved).**
A help text that prints a strict `<tool> help <COMMAND>` line says the tool
answers `help <word>`. Each subcommand that text names by invocation line
gains `help_word_attested` and is probed as `help <word>`, which gives it its
flags and descriptions (`brew`, issue #163). The word `help` is excluded. Rule
0's list wins. `BROWSER=true` joins the pager variables in the probe
environment. Docs/shapes.md S-189.

**A root text's own listing sentence opens `help <option>` probes
(2026-10-11).** git's root help says "'git help -a' and 'git help -g' list available
subcommands and some concept guides", pnpm's "use 'pnpm help -a' to list all
commands" and snap's "For a short summary of all commands, run 'snap help
--all'"; their short lists hold a fraction of the commands (git 23 of about
145, pnpm 18 of 43, snap none of 67). A root text with such a closed sentence
(rule 2d) is probed with each quoted invocation, and the listed commands join
the root's own. Documentation sections of the listing are dropped by their
group heading. The probes are pure listings; the new subcommands' own
`--help`/`-h` probes pass the existing `heading_attested` gate. Taken without
the maintainer present. One residual is open: `git gui`, `git citool` and
`gitk` answer `--help` with a man page, so the `-h` fallback runs them. On
macOS a Tk error dialog can open until the 10 s cap kills it. On Linux the
cleared environment has no `DISPLAY`. Docs/shapes.md S-214.

**Removing a fabricated flag is a fix, not a sweep loss (2026-10-03).** The
sweep-diff counts any flag that disappears as a loss. `chattr`'s `-+` was
invented from the operand `[-+=aAcCdDeijPsStTuFx]`, and the change that
removed it read as one lost flag. A lost flag counts as a fix when raw help
shows the tool never documented it and a fixture asserts it is gone
(`corpus/chattr/1.47.0`). Every other lost flag is still a loss.

**Rows of one document are different rows (2026-10-04).** `ffplay` prints
`-framerate` once per format section, 75 times, and the TUI showed 558 of
its 1136 flags: the background refill merges a node with its own
re-extraction, and `merge_entity_lists` bucketed every same-spelling row
into one, unioning their choices. Within one source document, two rows in
different sections are two flags, as the author printed them. Entities and
subcommands now merge by spelling only across sources: each is keyed by its
identity plus its occurrence index in its own list, so merging a node with
its own re-extraction is an identity. This supersedes the 2026-09-07 union
for rows from one document; `lsof` documenting `-T` twice now shows twice.
`corpus/lvcreate/2.03.16` asserts that a refill keeps each invocation
form's `--type` value on its own row. `cargo xtask corpus` also fails any
non-`[xfail]` fixture whose root changes when merged with itself.

1. **Cold-start cost is the top UX risk.** 10–25 s for cobra-heavy tools if
   extraction is eager [M-3]. Mitigated by lazy per-node extraction (§5.2),
   which must exist early, not in a polish phase; there is no cache (§11).
2. **Running other people's binaries can damage a machine.** Mitigated by §6, and
   §6 is only real because `exec/` is the sole module allowed to spawn processes
   and a test enforces it.
3. **Description coverage is the actual product value, and only per-framework
   grammars (§7 Tier B) and man-page enrichment (§7 Tier D, opt-in) supply it
   well.** A tool with no man page and an undetected framework — every
   internal company CLI, precisely the case "universal" is for — renders as
   names with sparse prose. This is the honest limit of the design and the UI
   must show it rather than hide it.
4. **Framework-profile drift across tool updates.** A framework's own
   `--help` template can change between versions; a profile has no
   automatic refresh beyond the fingerprint and grammar staying general
   (§7 Tier A′, Tier B).
5. **Tier B/C fragility across tool updates.** A `--help` layout can change
   between minor versions and silently degrade extraction. The confidence score
   and provenance footer exist so this fails *visibly*; the coverage harness
   (§13.1) exists so it fails *measurably*.
6. **Rendering untrusted text into a terminal.** Mitigated by §4.1 and by the
   border-integrity render tests (§13.3).
7. **Attribution and licensing of vendored data** (§14) — the most likely genuine
   legal issue, and the easiest to fix now.
8. **Windows is weakest for Tiers C and D.** Tier A (pure data) and Tier B (help
   text, which every tool has everywhere) carry that platform.
9. **Multi-page man discovery is unproven.** It is the highest-value un-built
   piece for classic Unix prose, and it is also the one most likely to need
   per-distro path fiddling — which brushes against the §1 invariant. Keep it
   general (`MANPATH` + `man -k`) or don't ship it.

---

## 17. Investigated and deferred: local NL search

**Decides.** This section is the authority on why mandible does not depend
on a local NL tool-calling model for search, recorded so the question is not
re-litigated.

**Rules.**

- Do not take a dependency on the Cactus inference engine.
- If the model is ever revisited, load the MIT ONNX export via `ort` or
  `tract` (both MIT/Apache-2.0), or reimplement the small architecture in
  `candle`.
- Avoid the prebuilt `needle-cq4.zip`. It is a proprietary quantization
  format tied to Cactus's kernels.

**Why.** A local tool-calling model (`cactus-compute/needle`, ~26–30M
params, MIT weights with an MIT ONNX export) was investigated for queries
that share no vocabulary with the target: *"squash my last 3 commits"* will
never fuzzy-match `rebase --interactive`. Four reasons argue against taking
it now.

- The claim that the CommandNode tree is almost exactly Needle's tool
  registry does not survive the data. `git` alone is 279 nodes and 2,999
  flags [M-1]. A 26M model with an 8k BPE vocab cannot take that as a
  registry. Retrieval would need to pre-narrow candidates first, and at that
  point retrieval does the work while the model only re-ranks, a materially
  different design.
- It needs a fine-tune to work on CLI phrasing. Needle was trained on
  general function-calling data (`get_weather(location)`), not the terse
  jargon of `git`/`ffmpeg`/`tar`. That is a data-generation project, not an
  integration.
- A cheaper approach probably captures most of the value. "squash my last 3
  commits" fails today because matching runs over names, not descriptions.
  Descriptions are already indexed for 2,979 git flags [M-1]. A BM25/tf-idf
  pass over description and example text should be tried first, and the
  residual failure set is what would justify a model.
- It inverts the product's identity: a fast, local, instant reference
  becomes a 61 MB ML dependency.

The model weights and the ONNX export are MIT. The Cactus inference engine
carries a custom, non-OSI license instead: free use is granted only to
individuals for personal, educational, or non-commercial use, to
organizations under both $2M funding and $2M revenue, to educational
institutions, and to 501(c)(3) nonprofits, with the grant terminating
automatically once a qualifying organization crosses either threshold. A
downstream user past those thresholds would need a commercial license from
Cactus Compute merely for using mandible, if mandible depended on that
engine.

Vendor-published figures in this section, parameter count, distillation
source, and throughput, are unverified vendor claims, not measurements.

---

## Appendix A — Measured baseline

Measured 2026-08-05 on Ubuntu (Linux 6.17, x86-64). Re-measure before treating
any of these as current.

- **[M-1] Vendored carapace snapshot.** 740 tools; 48,224 flag descriptions total;
  2,814 descriptions longer than 120 chars; 10 containing embedded newlines.
  `git` 279 nodes / 2,999 flags / 2,979 described. `docker` 162/836/836.
  `gh` 249/1,061/1,061. `curl` 273 flags. `tar` 171 flags. `ffmpeg` present but 0 flags.
- **[M-2] cobra probe shape.** `gh __complete ""` → 28 subcommands, **no flags**.
  `gh __complete "-"` → `--help`, `--version`. `gh __complete pr "-"` → `--help`,
  `--repo`, **and `-R` as a separate row with an identical description**.
  Output ends with a `:N` directive line on stdout; a human-readable directive
  note goes to stderr.

  **Correction (2026-08-17): the "empty word returns subcommands only" half of
  this entry is wrong, and was only ever measured at nodes that *have*
  subcommands.** cobra answers `__complete <path> ""` by emitting the node's real
  subcommands **and then appending whatever that command's `ValidArgsFunction`
  returns** — application code that reads live state. At a leaf there are no
  subcommands, so the response is *entirely* argument data. Measured on docker
  29.7.2, this box, with three `hello-world` containers present:

  ```console
  $ docker __complete container ""   # a node with subcommands
  attach<TAB>Attach local standard input, output, and error streams to a container
  commit<TAB>Create a new image from a container's changes
  ...
  :4
  $ docker __complete stop ""        # a leaf: RUNNING CONTAINER NAMES, bare
  mandible-canary-1
  mandible-canary-2
  :4
  $ docker __complete run ""         # a leaf: image names, bare
  vsnote:latest
  hello-world:latest
  :4
  ```

  This was a live defect, reported from real use: the reporter's own container
  names were rendered in the tree as docker subcommands, and each fabricated node
  was then warmed like any other (§5.2 step 4), multiplying the probe count by
  the size of a set that scales with the user's data rather than with the tool.

- **[M-2a] Which cobra candidates are really subcommands.** Method: walk both
  installed cobra binaries breadth-first to depth 3 via `__complete <path> ""`,
  classifying every response list as all-described, all-undescribed, or mixed,
  and reading each list against the tool's real command tree. Result, over **631
  distinct command paths** (`docker` 29.7.2: 253; `gh` 2.45.0: 378):

  | list shape | count | what they actually were |
  |---|---|---|
  | every candidate described (`name<TAB>text`) | 85 | genuine subcommand lists, all 85 |
  | every candidate undescribed (bare `name`) | 45 | argument data, all 45 |
  | mixed | 5 | argument data, all 5 |

  The 50 non-subcommand lists were container names, image names and tags, network
  names, buildx builder names, docker context names, and `gh project
  field-create --data-type`'s enum values. **No real subcommand appeared
  undescribed, and no argument value appeared in an all-described list**, which
  is why Tier E accepts a candidate list only when every candidate in it carries
  a non-empty description (§7 Tier E). The mechanism behind the rule is cobra's
  own formatting: it writes subcommand rows with `fmt.Sprintf("%s\t%s",
  subCmd.Name(), subCmd.Short)`, while a `ValidArgsFunction` returning a plain
  `[]string` produces bare rows.

  The 5 mixed lists were all `docker context <verb> ""`, whose completer
  decorates only the *currently selected* context (`rootless<TAB>current`) and
  leaves the rest bare. They are why a single undescribed candidate has to
  condemn the whole list rather than only itself: cobra marks no boundary between
  its own subcommand block and the appended argument block, so a described entry
  sitting in a list that also carries bare entries cannot be attributed to
  either.

  **Known residual, measured, not closed.** A completer that describes *every*
  value it returns is indistinguishable from a subcommand list in cobra's wire
  format. `docker context use ""` hits this on a machine with exactly one
  context, where the sole candidate is `default<TAB>current`; with two or more
  contexts the list is mixed and the rule closes it. Closing the one-context case
  would need a signal cobra does not provide.

  Two alternative designs were measured and rejected. (a) Probing cobra's own
  `help` command — `__complete help <path> ""`, which enumerates the command tree
  and never runs a `ValidArgsFunction` — is exactly right on `gh` (`gh __complete
  help pr ""` returns `pr`'s 20 real subcommands) and returns **nothing at all**
  on `docker`, which replaces cobra's help command. (b) Differencing against a
  sentinel positional — `__complete <path> <sentinel> ""` suppresses cobra's
  subcommand block, so `A \ B` is the subcommand set — works for 6 of 8 sampled
  paths, costs a third spawn per node (+50%), and still leaks `docker context
  use`, whose completer returns the same list either way.
- **[M-3] Recursive walk cost.** `docker`: 255 nodes, 232 spawns, 10.5 s.
  `gh`: 196 nodes, 182 spawns, 11.6 s. Both depth-capped at 3, one probe per node.
  ~40–65 ms per spawn.
- **[M-4] clap `CompleteEnv` availability.** `COMPLETE=zsh rg` → *"ripgrep requires
  at least one pattern to execute a search"*. `COMPLETE=zsh cargo` → ordinary help
  text. Neither supports the protocol.
- **[M-5] Man page availability.** Test container: 31 pages in
  `/usr/share/man/man1`, none for `git` or `curl`.
- **[M-6] libmandoc.** No `libmandoc*` in `/usr/lib/x86_64-linux-gnu`; `mandoc`
  available only as an apt source package.
- **[M-7] Pane width.** At 80 columns, a 35% tree pane is 28 cells; minus borders
  and a depth-3 indent, ~20 cells remain for name plus summary.
- **[M-8] `--help` stream and exit code.** `openssl --help`: 0 bytes stdout,
  2,908 bytes stderr, exit 0. `ip --help`: 0 bytes stdout, 972 bytes stderr,
  exit 255. `ffmpeg -h`: 5,365 stdout **and** 1,827 stderr.
- **[M-9] `conch-parser`.** Builds with *"the following packages contain code that
  will be rejected by a future version of Rust: conch-parser v0.1.1"*.
- **[M-10] Tier B phantom subcommands** (2026-08-05, first implementation).
  Tools with no subcommands at all reported: `tar` 39 nodes, `dd` 40, `less` 65,
  `zstdless` 65, `sed` 17, `zoxide` 13, `find` 11, `zramctl` 9. Phantom names
  were wrapped description fragments (*"treat them as errors"*, *"extracting
  (default)"*, *"silently skip over them"*) and `--format=` enum values
  (`gnu`, `oldgnu`, `pax`, `posix`). `tar` and `dd` were reported `ok` at
  `100% described`; only `less`/`zstdless` tripped `low-confidence`.
- **[M-11] Probes that write.** A coverage run invoking `--help` across 1,665
  `PATH` executables caused font-cache builders to write into the working
  directory, and `mysql_secure_installation` to write a `.my.cnf` containing an
  empty root password. `--help` is not reliably a read-only operation.
- **[M-12] Framework distribution** (2026-08-06, 1,634 executables in
  `/usr/bin`, `/bin`, `/usr/sbin`; 1,563 with usable `--help`). Classified by
  deliberately crude fingerprints: generic `Usage:` 31.2%, clap-v4 24.6%,
  GNU argp/getopt 15.5%, argparse 4.1%, picocli 2.0%, BSD-terse 0.6%,
  clap-v2 0.4%, then dotnet/urfave/go-flag/symfony/cobra/oclif/click ~1% total;
  unmatched 20.4%. **Three fingerprints cover 71%; about a dozen cover ~80%**,
  and better-engineered patterns would improve on that. Separately: flag
  descriptions from live `--help` parsing alone reached **87.0%** across the 904
  tools absent from the carapace catalog, versus 99.5% for the 251 tools in it.
- **[M-14] What a man-page tier would actually recover, measured before
  building one.** Of the 724 tools the PATH sweep still rates weak (verbatim,
  no-tier, low-confidence, or zero/poorly-described flags), **164 have a man
  page whose flag-tagged entries outnumber what mandible finds today**, worth
  about **2,515 option entries**. 472 have a man page with no flag-tagged
  entries at all (prose only — roff would not help them), and 78 have no page.
  The gainers are not obscure: `ssh` 52 entries against 0 today, `bash` 162
  against 18, `ps` 58, `tcpdump` 82, `mdadm` 125, `dash`/`sh` 65.

  Three design constraints fell out of the measurement. **Do not gate on an
  `OPTIONS` section** — `bash`, `ps` and `tmux` document options under
  `DESCRIPTION`, and that gate alone cost 28 tools; gate on the *tag line*
  beginning with a flag, which is also what excludes examples (`ps` tags its
  examples with `.TP`, and a looser rule counted them, inflating the estimate
  to 276 tools / 4,923 entries before it was corrected). **Target man(7)
  `.TP`/`.IP` + `.B`, with `.It Fl` for mdoc** — only ~20 of these pages are
  mdoc, so an mdoc-first plan aims at the wrong majority; combined with [M-6]
  and `#![forbid(unsafe_code)]` ruling out C FFI, a pure-Rust subset parser is
  both smaller and unblocked. And **fire only as a zero-confidence fallback**,
  which keeps staleness away from the ~1,500 tools that already parse and
  avoids authority-merge questions entirely.

  Note also that [M-5]'s "31 man1 pages" is a bare-container artifact and
  understates real systems badly: the machine this was measured on has 9,515.

  2,515 is an upper bound — entries *present in the pages*, not entries a
  parser would extract cleanly.

- **[M-13] Artifact fingerprinting beats prose fingerprinting.** `strings` over
  the binary: `docker` contains `spf13/cobra` 583×, `gh` 283×; `git` and
  `ripgrep` contain zero (correctly — hand-rolled C, and ripgrep dropped clap
  for a custom parser). Meanwhile a help-text signature keyed on cobra's usual
  `Available Commands:` **missed `docker` entirely**, because docker prints
  `Common Commands:`.

- **[M-16] git's subcommands are recoverable today, via `-h` — and the man
  tier as designed would not recover them** (2026-08-10, git 2.43.0,
  aarch64). Found by running the TUI by hand, not by any gate.

  `git <sub> --help` does not print help: it execs `man` and renders
  `GIT-COMMIT(1)`. The man-page banner check catches that and correctly
  degrades to verbatim (§7 Tier B step 3), so **all 22 of git's listed
  subcommands render as raw roff output** while the root parses cleanly.

  **[M-14]'s design does not reach them.** It targets man(7) `.TP`/`.IP`
  + `.B`. git's 184 `git-*.1` pages contain **zero `.TP` macros** — they are
  asciidoc-generated and mark options as bold-run paragraphs
  (`\fB\-\-amend\fR`, 2,426 occurrences, an inflated upper bound since
  inline cross-references repeat). So the tier spec §7 Tier D names git as
  its highest-value case would recover approximately nothing from git.
  Reconciling Tier D with [M-14] must also account for the asciidoc-
  generated dialect, which is a *generator*, not a tool — §1-clean, and the
  same unit of knowledge Tier A′ already parses by.

  **The cheap path is a probe-ordering rule, not a new tier.** `git commit -h`
  prints an ordinary two-column option table the generic grammar already
  handles. Measured across the 22 listed subcommands: **501 option lines on
  21 of them** (only `bisect` yields none). mandible extracts **zero** today,
  purely because the `-h` fallback fires only when `--help` produced *no
  output on either stream* — and a man page is plenty of output.

  The fix is to treat *detected as a rendered man page* as "no usable help"
  and fall back to `-h`, reusing the banner detection that already exists.
  Keyed on an observable property of the output, never on the tool name. The
  one hazard is already contained: `-h` is an action flag on machine-state
  tools, and `HELP_ONLY_PROBE` restricts those to exactly `--help`
  regardless (§6 rule 0).

  **The exposure set, now measured** (2026-08-10, same machine — aarch64,
  2,266 tools on `PATH`; CI's x86-64 image carries ~2,832 and its list will
  differ, so the authoritative run is CI's). The coverage harness gained a
  `man` column that re-runs the existing banner check over text the pipeline
  **already captured** (`CommandNode::unparsed`), so the enumeration costs no
  new probe and no new argv shape — which matters, because measuring an argv
  broadening by performing one would be circular.

  **Six tools have a man-shaped root `--help`:** `byobu`, `byobu-screen`,
  `byobu-tmux`, `git-receive-pack`, `git-upload-archive`, `git-upload-pack`.
  All six currently render `verbatim` with zero flags. None belongs to the
  process-signalling or machine-state classes §6 rule 0 restricts, so the
  measurement campaign for the risky sub-case is six named binaries rather
  than a survey.

  **`verbatim` would have been a 50× overestimate as a proxy.** The same
  sweep reports `verbatim_count=314` against `man_shaped_count=6`: a root
  degrades to verbatim overwhelmingly because nothing parsed, only rarely
  because it printed a man page. Anything reasoning about man-page exposure
  from the verbatim column is wrong by a factor of fifty — the distinction
  has to come from the banner check itself.

  Adding the column changed no parse: `pct_described` 94.18%, `no_tier` 2,
  `suspicious` 1, identical to the run before it. `git`'s own root correctly
  reports **not** man-shaped, which is the true negative that matters — it is
  git's *subcommands* that print man pages, not its root.

- **[M-15] The declination tax: 378 tools report `ok` with zero flags**
  (2026-08-10, mandible 0.2.2 at 7384b6f, aarch64 — note this differs from
  the x86-64 baseline above, and that difference is itself an argument for
  pinning the sweep's environment). Of the 1,895 tools the full-`PATH` sweep
  rates `ok`, **378 (20%) carry no flags at all.**

  This is the exact counterpart to [M-10] and it is invisible to every gate
  §13.1 currently defines. [M-10] was *fabrication* — invented nodes inflate
  `%described`, which the structure-sanity column now catches. This is
  *declination*: a tool the grammar refused to read rather than risk
  fabricating from. It depresses no metric, because a node with zero flags
  has no described-ratio to report at all — the scoreboard prints `—` and
  the tool is excluded from the aggregate rather than counted against it. So
  every precision tightening in `help_text/sections/` (the apt-get prose
  rule, the mysqlslap same-indent rule, the curl usage-continuation rule)
  could pay for itself in recall elsewhere on `PATH` and nothing would say so.
  §13.1's own lesson applies to its own gate set: a metric a failure mode
  can slip past is worse than no metric.

  **Method:** the checked-in scoreboard, filtered to rows with status `ok`
  and a flag count of 0. Deliberately *not* re-derived by shelling out to
  378 binaries — probing outside `exec::run_inert` bypasses every §6 rule,
  so the finer breakdown below has to be computed inside the harness.

  **Not measured, and worth measuring in the harness:** how many of the 378
  publish flags only in a **usage synopsis**. Spot-checked by hand, that
  case is real and includes marquee tools — `git --help` documents
  `-v/--version`, `-C <path>`, `-p/--paginate`, `--git-dir=<path>` and eight
  more entirely inside its `usage:` block, and mandible extracts none of
  them (`help_text::sections::extract_positionals` mines that block for
  positionals only). `zipinfo` is the same shape. The class is not uniform,
  though, and the honest counterexample matters: `apt-get`'s zero flags is
  **correct** — apt 2.8.3's help has no options section at all — so the 378
  is an upper bound on what any single grammar could recover, not a target.

- **[M-17] The `/dev/tty` hazard behind the `mandible systemctl` freeze
  report, and what actually triggers it** (2026-08-11, systemd 255, less
  643, dash (Ubuntu `/bin/sh`), aarch64, Ubuntu 24.04). A user reported
  `mandible systemctl` freezing their entire TUI, with a pager observed.
  The working theory — `env_clear()` leaves `PAGER` merely *absent*,
  which lets a pager-searching tool go find `less` itself, combined with
  `process_group(0)` not severing the controlling terminal — turned out to
  be right about the mechanism and wrong about which half of it fires for
  `systemctl` specifically.

  **The `PAGER`-absence half does not hold, measured.** systemd's own
  pager gate checks `isatty` on its *own* stdout and stderr before ever
  consulting `PAGER`, and `run_inert` always makes both pipes. A sweep of
  all 74 `systemctl` verbs plus the root, each probed with both `--help`
  and `-h` under the exact sanitized environment `run_inert` uses (run
  inside `unshare -rpf --mount-proc` — read-only queries only, no
  privileged verb was actually dispatched, confirmed by identical output
  across every verb, see the second half below), found **zero** pager
  invocations: every one of the 148 probes produced byte-identical global
  help text to plain `systemctl --help`, with empty stderr and no
  descendant process of any kind. Confirmed at the `less`-binary level
  too, directly via `strace -f -e trace=openat,open`: `less` never
  attempts `open("/dev/tty")` once its own stdout is non-tty — true both
  with no controlling terminal available at all, and (built for this
  measurement, using `openpty()` + `login_tty()` to give a throwaway
  process a real pty as its controlling terminal, standing in for a real
  interactive session) with one genuinely available. `less`'s decision is
  keyed entirely on its own fds, not on whether a reachable controlling
  terminal exists.

  **The session half is real, demonstrated with a positive control.**
  Confirming `process_group(0)`'s residual risk needed a program that
  wants a controlling terminal *unconditionally*, since no argv this
  crate actually constructs against any known tool was found to do so in
  this environment. Built directly: a shim run under the same rig (real
  pty as controlling terminal via `login_tty`, probe spawned exactly as
  `run_inert` spawns it) that does nothing but `open("/dev/tty")`.
  **Under `process_group(0)` alone, it succeeds** — the descendant reaches
  the real controlling terminal, exactly the mechanism the bug report
  pointed at, regardless of which tool or argv triggers it. **Spawning the
  probe as the leader of a new session** (`pre_exec` + `setsid()`, this
  crate's one audited `unsafe`) **makes the same call fail with `ENXIO`.**
  This is `mandible-extract/tests/exec_policy.rs`'s `dev_tty_hazard::
  probe_cannot_reopen_the_controlling_terminal` test, verified to fail
  against the pre-fix code and pass against the fix — the AGENTS.md §2
  discipline of a fixture that has actually been made to fail once, not
  prose alone.

  Building the positive control itself needed two non-obvious fixes,
  recorded here since they'd otherwise cost the next person the same
  half-day: (a) `openpty()` must happen *before* the worker becomes a
  ctty-less session leader, or a plain `open()` risks auto-acquiring the
  terminal ambiguously; and more load-bearing, (b) **the pty's master
  side must stay open** — closing it (even in a different process that
  merely held a copy of the fd) hangs up the slave, and `TIOCSCTTY`/
  `login_tty` on a hung-up slave fails with `EIO`, which is easy to
  misread as "the fix already worked" when it is actually a broken rig.

  **Net effect:** both fixes shipped regardless of which half caused the
  original freeze — the pager variables (rule 6) as defense-in-depth
  against a tool whose own pager gate is weaker than systemd's `isatty`
  check, and the session change (also rule 6) because it is the only one
  of the two demonstrated, by measurement, to actually close a real
  `open("/dev/tty")` path. The exact trigger on the reporting user's own
  machine remains unreproduced — this sandbox has no controlling terminal
  at all ([`AGENTS.md` §3.2](./AGENTS.md)), so the user-visible freeze
  itself could not be attempted directly, only the underlying mechanism.

- **[M-18] `systemctl <verb> --help` is safe — measured, not assumed**
  (2026-08-11, same environment as [M-17]). Prompted by rule 0's own
  precedent: `shutdown -h` looked harmless until measured and turned out
  to attempt the real halt, stopped only by polkit. `systemctl`'s verb
  list includes `reboot`, `poweroff`, `kexec`, `halt` and other
  machine-state actions, and the background tree warmer will probe
  `HelpLongForPath` (`systemctl <verb> --help`) for every one of them —
  `HELP_ONLY_PROBE` (rule 0) matches on the *binary's file name*, so it
  restricts the standalone `reboot`/`poweroff`/`halt`/`shutdown`
  multi-call symlinks but not `systemctl` invoked with one of those words
  as a verb.

  All 74 verbs from `systemctl --help`'s own listing, each probed as
  `systemctl <verb> --help` and `systemctl <verb> -h` under the sanitized
  environment (inside `unshare -rpf --mount-proc`), produced output
  **byte-identical** to plain `systemctl --help` — including `reboot`,
  `poweroff`, `kexec`, and `halt` — with empty stderr and exit 0 for
  every case. This is the opposite finding from `shutdown -h`: on
  `systemctl` (unlike its standalone multi-call-binary symlinks), `-h` is
  a genuine alias for `--help`, and GNU getopt's permutation intercepts
  it globally before verb dispatch, for every verb tested, not just the
  ones already covered by rule 0. No change to `HELP_ONLY_PROBE` or any
  other safety list is needed; this closes the concern rather than
  extending the list.

- **[M-19] The actual mechanism behind the `mandible systemctl` freeze:
  a self-similar background-warmer fan-out, not a pager and not `/dev/tty`**
  (2026-08-12, systemd 255, mandible at `fd5212f`, aarch64, 4-core sandbox
  with a working `systemctl`/PID 1 — not the bare container [M-5]/[M-17]
  measured in). [M-17] and [M-18] closed the tty-reachability and per-verb
  safety questions but left the freeze itself unreproduced. It reproduces.

  **Reproduced under `scripts/pty_screenshot.py`, which forks a real pty.**
  `mandible systemctl` under the harness: pressing `j` (move selection
  down) up to 75 times in a row produced **zero change on screen** — same
  frame, byte-for-byte, every capture — while `mandible git` under the
  identical harness updates on every single keystroke. Eventually (around
  the 75th key, ~45s of wall time on this machine) exactly one keystroke
  got through, then it froze again. Ruled out as a screenshot-tooling
  artifact by first confirming `git` visibly changes pane content (not
  just highlight color, which the plain-text capture can't see) on one
  `j`, and by checking with `ps`/`/proc` mid-run.

  **Failure shape: the event loop starved, not a blocked process.** While
  frozen, the `mandible` process was in state `S` (interruptible sleep,
  not `D`), and `ps` showed **132% CPU** across its threads — actively
  running, contending for the CPU, not blocked on a syscall. This is
  the "event loop starved" shape, not a hung child, not a `/dev/tty` reopen, not corrupted
  terminal state — the terminal state and the process were both fine, the
  main thread just never got scheduled back around to `event::poll` and
  `term.draw` (`mandible/src/app_runner.rs`'s `run_loop`) for tens of
  seconds.

  **Root mechanism, confirmed at the shell and then via the extraction
  API directly.** `systemctl`'s GNU getopt permutes `--help` to the front
  of argv regardless of what precedes it, and `systemctl` never validates
  a verb before help dispatch — so `systemctl <anything...> --help`
  prints the tool's own root help, byte-identical, no matter how many
  words come first or what they are:

  ```text
  $ diff <(systemctl --help) <(systemctl preset-all get-default daemon-reload halt reboot --help)
  (no difference; exit 0)
  ```

  Calling `Runner::fill_node` directly (the same call the background
  warmer makes) against `systemctl`, `systemctl preset-all`, and
  `systemctl preset-all get-default` in turn showed all three reporting
  **the same 18 subcommands** — because `HelpTextTier::extract_node`
  (`mandible-extract/src/help_text/mod.rs`) has no way to know a probe's
  output describes the root rather than the node it was asked about, so
  it reads the root's "Commands:" section a second (third, fourth…) time
  and reports it as that subcommand's own children.

  **Why that becomes a freeze, not just wrong data.** The background
  `Warmer` (`mandible/src/background.rs`) cascades every discovered
  child's fill unconditionally — "every fill queues the children it just
  discovered" — with no cycle or self-similarity detection (unlike the
  cobra tier's own visited-set protocol, [M-2]). 18 children each
  (wrongly) reporting 18 children of their own is 18², then 18³ = 5,832,
  bounded only by `MAX_WARMED_NODES` (4,096) — a global submission cap,
  not a depth cap. Reaching it means thousands of concurrent
  `systemctl <phantom path...> --help` spawns queued on a
  16-thread pool (`available_parallelism() * 4` clamped to `[4, 32]`; 4
  cores here) plus their stdout/stderr reader threads, all contending
  with the single UI thread for the same 4 cores — enough scheduler
  pressure, measured, to starve a 100ms poll loop for 45+ seconds, which
  is exactly what a user experiences as "the TUI froze."

  **The fix: recognize the hazard from an observable property of the
  output, the same discipline [M-16] used for man-page detection — never
  the tool's name.** `HelpTextTier` now remembers each tool's root
  `--help` text (keyed by resolved binary path) the first time it probes
  the root, and compares every later subcommand probe's raw text against
  it. A byte-identical match degrades that node to verbatim (spec §7
  Tier B step 3 — "never fabricate, degrade to verbatim", the same
  existing machinery a structurally-implausible parse already uses,
  factored out as `verbatim_node`) instead of reporting the root's
  subcommands as its own: `children_filled: true`, `subcommands: []`, raw
  text still available to the `t` view. An empty `subcommands` list is
  what stops `probing::cascade`'s loop from queuing anything further
  for that node, so the cascade halts at depth 1 instead of growing
  exponentially. This generalizes to any multi-call binary or getopt
  permutation with the same behavior, not just `systemctl` — the check
  never inspects the tool's name.

  **Verified no longer reproducing, same pty harness, same commands.**
  Post-fix, `mandible systemctl` under `pty_screenshot.py`: every `j`
  press updates the pane immediately (`preset-all` →`get-default` →
  `show-environment` → …, all 18 of the root's children, one per
  keystroke), matching `git`'s responsiveness exactly. A 40-keystroke
  stress run completed in the harness's own nominal wall-clock time
  (~26s for 40 keys at the harness's fixed pacing) with no stall at any
  point. `HelpTextTier::extract_node`, called the same way against the
  same three-level `systemctl` path directly, now reports 18 subcommands
  at the root and **0** at the first child (previously 18/18/18).
  Regression tests
  (`mandible-extract/src/help_text/mod.rs::tests::
  a_subcommand_probe_identical_to_the_root_does_not_fan_out` and
  `::a_subcommand_probe_merely_similar_to_the_root_is_parsed_normally`)
  pin both the positive case and the negative one (a subcommand that
  shares a preamble with the root but is not byte-identical still parses
  its own real flags) — the first, verified against this section's own
  discipline, fails against the pre-fix tier with the exact symptom
  above (`["preset-all", "get-default"]` reported as the child's own
  children) and passes against the fix.

  The full workspace test suite (584 tests, two more than the 582 this
  investigation started from) and all 6 corpus fixtures stayed green
  throughout — that guard was keyed on exact equality with the root, so
  it never fired for a genuinely distinct subcommand's genuinely distinct
  help text, corpus fixtures included.

  The guard compares a command path's selected help with its strict path
  ancestors for the same resolved binary in the current root generation.
  A match degrades that node to verbatim with an empty, known-complete
  child list. Siblings, unrelated paths, other resolved binaries, and
  merely similar documents never match. The history keeps a hash and a
  length for each path, so an exact repetition is a hash match. It holds
  at most 4,096 documents and at most 4,096 resolved binary histories. A
  full history records nothing and the node parses normally.

- **[M-21] Metric-design incidents and the defect-family detector fixes**
  (2026-08 batch, seed-2 audit of 94 tools). Five incidents produced §13.1b's
  five rules: [M-10]'s fabricated `tar` nodes inflated `%described`; [M-16]'s
  `verbatim` status conflated "nothing parsed" with "printed a man page," a
  fifty-times overestimate (314 vs 6); `waagent2.0` flipped `ok` → `verbatim`
  between two runs of identical code as its elapsed time halved (41.9s →
  21.4s) near a 10s extraction cap, a machine-load artifact rather than a
  regression; [M-15]'s synopsis-flag recovery fell foul of an unconditioned
  denominator; and `pct_described` read as an accuracy claim it never made.
  After the fixes, `pct_flags_with_text` on a 2,266-tool `PATH` sweep reads
  94.19%, within 0.01 of the pre-[M-15] figure, with the recovered flags kept
  in the raw total and 204 tools moving `low-confidence` → `ok`.

  K1's three sub-shapes (single-dash-long, bundled-short-flag,
  repeated-char-flag) are now each detected and repaired separately, ratchet-
  gated at zero. Fleet counts at time of fix: single-dash-long 132 tools,
  8,784 flags (17.6% of all flags mandible extracted); bundled-short-flag 58
  tools, 465 flags, closing at 0/0 with 489 flags gained across 67 tools on
  the after-sweep; repeated-char-flag closed 5 fixtures
  (`killsnoop.bt`, `naptime.bt`, `opensnoop.bt`, `tcpaccept.bt`,
  `threadsnoop.bt`). K2 (the existence detector's own tokenizer gap) was
  characterized on a 2,302-tool sweep at 656 false fabrications, of which 613
  (93%) were three detector-artifact classes now fixed, leaving 43 genuine
  parser defects (42 a mis-merged GCC alias, one an invented `dockerd -h`).

  The bundled-short-flag fix is the worked example of the full detect-to-fix
  loop (§13.4): audited at 6 tools, detected fleet-wide at 58, fixed, and the
  detector's own calibration against the labelled set immediately inverted to
  0% recall as those fixtures started parsing correctly — the expected
  behavior a fixed family's calibration takes on (§13.1e).

  `xtask audit reclassify`'s replay-from-frozen-captures redesign was
  measured directly: a naive serial pass over a 500-tool `PATH` slice on a
  4-core machine took 135s, longer than the ~123s live-probing freeze it
  replaced; a `rayon`-parallel pass took ~65s, roughly half. The win is the
  removal of subprocess spawns and probe-timeout cost, not an unconditional
  "seconds regardless of scale" claim; what remains scales with population
  size and CPU, not with probe count times timeout.

- **[M-22] Residue ranking findings, and corpus fixture scale** (seed-2
  audit set, 84 tools with a verdict and a capture). Residue ranking found
  unaccounted rows on 12 tools; all 12 were already labelled `wrong` or
  `incomplete`, and none of the 32 tools judged `correct` left any residue —
  a low-recall, high-precision signal (8 of 43 defective tools reached the
  ranking threshold). It also found a real gap in a fixture that was green,
  snapshot-blessed, and contract-gated throughout: `corpus/tar/1.35` was
  missing four real flags (`--old-archive`, `--portability`, `--pax-option`,
  `--posix`), nested inside a choice block whose parser never dedented
  before resuming the options table — the `bare_block_end` fix (a bare block
  ends where a flag row resumes) closed it and was confirmed to change
  exactly two trees fleet-wide (`tar` and `sg_dd`) across all fixtures.

  Corpus scale: 82 fixtures, 68 passing, 14 `[xfail]`, 0 unexpectedly
  failing, as reported by `cargo run -p xtask -- corpus`. Eleven are
  hand-captured against a real installed version (`git`, `tar`, `curl` at two
  versions, `du`, `gcc`, `ffmpeg`, `lsof`, `unzip`, `zoxide`,
  `mariadb-check`); the other 71 are `audit-seed2` fixtures staged from the
  seed-2 human audit via `xtask audit fixtures`.

- **[M-23] Evidence-gating cost and benefit, Tiers C and E.** Tier C's
  completion-script probe, sent unconditionally before its evidence gate
  existed, cost a full-screen program with no `completion` subcommand two
  `PROBE_TIMEOUT` waits: `vim.basic` measured 20,304 ms before the gate,
  287 ms after; `bashbug` 20,657 ms → 49 ms; `jconsole` 40,081 ms →
  22,065 ms (the remainder is Tier B's own `--help`/`-h` pair, not this
  tier); `docker-proxy` 239 ms → 221 ms. Across 19 hand-picked real tools
  including those four, `--doctor` output was byte-for-byte identical
  before and after, and Tier C contributed to none of them either way in
  this sample — a sample, not a fleet measurement.

  Tier E's `__complete` probe, gated to cobra-identified binaries only:
  measured full-`PATH`, 2,248 tools joined, before and after, zero status
  transitions, zero flag-count changes, identical aggregate
  `pct_flags_with_text` (94.83% both sides). Tools eligible for the probe
  fell from every tool swept (2,302) to 5 (`docker`, `dockerd`, `gh`,
  `git-lfs`, `ollama`) — the speculative form was contributing nothing to
  extraction while carrying the whole risk of a bare invocation reaching an
  unrelated tool.

- **[M-24] Process-containment residuals.** A developer box accumulated 622
  orphaned processes from probes whose descendant daemonised and left the
  process group: `blkmapd` ×148, `rpc.idmapd` ×144, `rpc.gssd` ×144, plus
  `sudo_logsrvd` listening on `0.0.0.0:30343` and `[::]:30343`, `guacd` on
  `127.0.0.1:4822`, and `pam-auth-update` burning a full core for three
  days, the oldest five days old. Not a hang: all 2,302 `probe-start` lines
  in a traced sweep had a matching `probe-done`, so every probe returned
  normally. The child-subreaper reap (§6 rule 4) closed this.

  Separately, the scratch-directory redirect (§6 rule 8) does not stop a
  probe that daemonises from surviving past the timeout, since the timeout
  only kills the process group. A CI sweep loses roughly three shards in
  sixteen to the runner being reclaimed; instrumenting both sides named the
  tools that start and never finish: `chromedriver` (starts a
  browser-driver server), `vimtutor` (launches vim), `ghci` (opens a REPL),
  `syscount.bt` (attaches kernel probes). This residual is documented, not
  closed, and needs OS-level sandboxing to close fully.

---

## Appendix B — What changed in revision 2

| Area | Revision 1 | Revision 2 | Why |
|---|---|---|---|
| Tier priority | One `priority: u8`; first tier wins | Two-axis `Authority` (structural/prose); attempt order is cost, conflict order is authority | The best-structure tier is usually not the best-prose tier [M-1] and [M-2] |
| Tier ordering | Tier 0 (native) first | Tier A (catalog) first | Catalog is 740 tools / 48k descriptions for zero spawns; clap `CompleteEnv` is nearly absent [M-1] and [M-4] |
| Extraction trait | `extract() -> whole tree` | `extract_node(path)` + laziness | Eager extraction is 10–25 s for docker/gh [M-3] |
| Cost model | Absent | §5.1, with measurements | Largest UX risk in the project |
| Execution safety | Implicit; probe ran bare binaries | §6, binding rules + enforcement test; `exec/` is the only module allowed to spawn | Running an arbitrary binary bare is not a cheap operation |
| Provenance | One enum per node | Per-field, with `Source` list | Per-node provenance is inaccurate after a merge, and an inaccurate trust badge is worse than none |
| Text handling | Unspecified | `Text::sanitize` as an IR invariant | Root cause of the border corruption reverted twice |
| Flag identity | `same_flag` on long name | Alias pairing before merge | Sources emit `--repo` and `-R` separately [M-2] |
| IR fields | — | `hidden`, `deprecated`, `choices`, `group`, `inherited`, `children_filled` | Needed for correct display and lazy fill |
| Search | Flags folded into parent haystack | Flags are first-class index entries; hierarchy-preserving filter | "Find the flag" is the core job; flat filtering breaks navigation |
| cobra protocol | One probe | Two probes + depth cap + visited set + alias detection | One probe returns zero flags [M-2]; unbounded recursion is reachable |
| `--help` capture | stdout, exit 0 | stdout **and** stderr, any exit code | `openssl`/`ip` fail the revision-1 rule [M-8] |
| Tier B recursion | Root only | Per-node, lazily | Root-only yields no subcommand flags |
| Man tier | System `libmandoc` | Vendored mandoc + `cc`; multi-page discovery | Not a system library on Linux [M-6]; `git`'s tree lives across `git-*.1` |
| Shell parser | `conch-parser` | `brush-parser` | Unmaintained; future-incompat warning [M-9] |
| Catalog storage | 11 MB `include_str!` | Indexed, one tool deserialized per lookup | Whole-catalog deserialize per lookup |
| Cache key | Binary content hash | Path/size/mtime/inode + versions; negative caching | Hashing a 50 MB binary costs more than the parse |
| Layout | 35%/65% | `Min(24)` + fill, responsive breakpoints | 35% is ~20 usable cells at 80 columns [M-7] |
| Testing | Golden files | Golden files + **coverage harness** + real-argv, exec-policy, sanitization, border-integrity, fuzz | Makes universality measurable; a mocked-past argv bug shipped a dead tier |
| Data licenses | Absent | §14 table + `NOTICE` requirement | Most likely genuine legal exposure |
| Packaging | Absent | §15 | Shipping to crates.io/deb/rpm constrains layout from day one |
| NL search | Phase 6 feature | §17, deferred with reasoning preserved | Registry-size claim fails on real data; needs a fine-tune project |
| UX | — | `y` copy, `?` overlay, `--doctor`, designed degraded states | Copying the flag is the end of the core journey |

**Post-revision-2 note (2026-08-11): `pct_described`'s denominator changed.**
Not a revision bump on its own, but worth recording here because it changes
what every historical scoreboard number *means* — a reader comparing an old
`coverage-scoreboard.txt`/`coverage-scoreboard.ci.txt` figure against a new
one needs to know the ratio itself moved, not just the tools underneath it.
`pct_described` was `described / total`; it is now `described / describable`
(§13.1b's metric design rules), excluding flags whose only source is a usage
synopsis (`mandible_core::Source::HelpTextSynopsis`, spec [M-15]) from the
denominator, since a synopsis carries spellings, never prose, by
construction. A scoreboard produced before this change has no
`describable_flags` field in its `# aggregate:` footer at all (it defaults
to `0.0` on parse, per `parse_aggregate_footer`'s doc comment) and its
`pct_described` was computed over raw `total_flags`; a scoreboard produced
after it has both fields, and `pct_described` is over `describable_flags`.
The raw flag count (`total_flags`, and the per-row `flags` column) is
unaffected either way and remains directly comparable across the change.

**Post-revision-2 note (2026-08-11, later same day): the column was renamed,
its ratio unchanged.** A second, independent change from the denominator one
above — worth its own entry because it changes what a historical
scoreboard's *column header* means, not what any number in it is. The
scoreboard's `%described` column and its `pct_described` aggregate/footer
field are renamed `%flags_text`/`pct_flags_with_text`: same computation
(`described / describable`, per the note above), same value on any given
scoreboard, only the name changed. The rename exists because `%described`
reads as an accuracy claim — "this flag's text is correct" — when all it has
ever measured is presence — "this flag has text attached" — and `lsof`
(`corpus/lsof/4.95.0`, `[xfail]`) is the proof the gap is real: it scored 79%
"described" while roughly a quarter of its flags carried a different flag's
description, misread from a three-column options table the generic parser
reads as one. See §13.1's note on the misattribution detector
(`xtask/src/misattribution.rs`), the instrument this incident motivated, and
§13.1b's added fifth metric-design rule on names as part of a metric's
design. A scoreboard written before this rename has `pct_described=` in its
`# aggregate:` footer instead of `pct_flags_with_text=`;
`parse_aggregate_footer` reads both, mapped to the same field, so `--check`
against an old baseline still works. Every scoreboard, old or new, also now
carries a literal `# accuracy: unmeasured` line — not parsed by `--check`,
just a standing, honest reminder that nothing here measures correctness yet.

**Post-revision-2 note (2026-08-12): the "anti-fabrication oracle" is two
checks, not one.** WS4 originally described a single instrument; building it
found that misattribution (`xtask/src/misattribution.rs`, added first) and
existence (`xtask/src/existence.rs`, added by this note) check different
things with different victims — see §13.1's own account of both. The
scoreboard gains an `exist` column (right after `misattr`, same tightly-packed
right-aligned style) and the `# aggregate:` footer gains
`existence_fabrication_tools=`, appended after
`misattribution_column_aligned_tools=` and before `total=`. A scoreboard
written before this change has neither key; `parse_aggregate_footer` defaults
`existence_fabrication_tools` to `0` on such a scoreboard, so `--check`
against an old baseline still works. `xtask/src/transition/`'s fixed-offset
row parser (`row_offsets`) was updated in the same change to recognize the new
column's width (`has_existence_column`, mirroring the existing
`has_misattr_column`) — without it, `sweep-diff` would have silently misread
every `status` field on any scoreboard carrying the new column, since that
field is sliced by trailing character offset, not by name. Caught by
strengthening `parses_a_freshly_rendered_scoreboard_back_out` to assert
`status`'s actual value (not just that a row with the right key exists)
rather than by any gate — worth recording here because the failure mode is
exactly the kind a presence-only test stays green through.
