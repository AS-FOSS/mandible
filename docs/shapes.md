# Shape atlas

`--help` text from real tools repeats a small set of structural shapes: a
three-column options table, an alias run, a wrapped description that starts
with a dash, a modifier table, and so on. This file is the single place that
knowledge lives. Source comments that used to narrate a shape in full should
shrink to a pointer at the matching id below.

One entry per shape. Each entry carries exactly five fields:

- `id`: stable, `S-NNN`, assigned in write order, zero-padded to three
  digits. Ids are permanent and are never renumbered later.
- `looks like`: 2 to 4 lines of real help text, taken verbatim from a
  capture or from the source comment that named the shape.
- `tools`: comma-separated tool names the source material names as
  exhibiting the shape. `unnamed` when the source names none.
- `handling`: what the parser does with the shape, or that the shape is
  refused and why.
- `fleet`: a count and a date when the source material gives one, else
  `not measured`.

A tool exhibiting a shape already in this atlas adds its own name to that
entry's `tools` field and nothing else. It does not get a new entry.

### S-001: usage-line entry point, three shapes

- id: S-001
- looks like: |
      usage: git [-v | --version] [-h | --help] [-C <path>] [-c <name>=<value>]
                 [--exec-path[=<path>]] [--html-path] [--man-path] [--info-path]
      nfsidmap: Usage: nfsidmap [-vh] [-c || [-u|-g|-r key] || -d || -l || [-t timeout] key desc]
- tools: git, nfsidmap, wpa_cli, gh, busctl, journalctl, pidof
- handling: An ordinary usage:/Usage: line opens a usage block anywhere. The C fprintf
  idiom, tool name then ": " then usage:, is a second entry point, recognized
  only once the tool's own name is already known. A bare USAGE heading, or no
  heading at all with the synopsis line itself opening on the tool's own name,
  is a third, narrower entry point used only before the document's real body
  starts. The existence-checking oracle re-exports these same entry-point
  predicates rather than re-deriving a second copy that could drift out of
  sync with a real fix. An operand recovered from this third, unlabelled shape
  still reports as invented today, since the oracle's own synopsis scanner
  recognizes only labelled lines; measured at 3 affected tools
  (dbus-cleanup-sockets, dbus-run-session, lvreduce).
- fleet: 94 tools on one before/after sweep for the unlabelled/fprintf entry points;
  3 tools for the unlabelled-operand reporting gap, not dated

### S-002: escape bytes corrupt heading detection

- id: S-002
- looks like: |
      [0mCommands:
        list       List items
        show       Show one item
- tools: systemd-creds, varlinkctl, systemd-sysext, systemd-confext
- handling: An ANSI reset code glued onto a heading fused with the heading's first
  letters into one alphanumeric run, so the heading-word test never matched.
  mandible_core::strip_escapes now runs once over the whole raw document
  before any layout analysis. systemd-sysext and systemd-confext still fail,
  since their command rows sit under prose with no heading at all.
- fleet: 2 tools recovered on a full-PATH sweep, 0 other flag or subcommand changes,
  2026-08-30

### S-003: colon as the spec/description separator

- id: S-003
- looks like: |
      [-d] [-hr] [-s] [-V] DEVICE
      -d : output debug
      -hr: Set Honor Reservation bit
      -V: print version string then exit
- tools: sg_emc_trespass
- handling: find_colon_separator_gap is a new fallback in find_description_gap, tried
  only after the two-space and equals-token fallbacks find nothing. It
  recognizes a lone spaced colon or a glued trailing colon on an otherwise
  spec-shaped token, never a heading word like Options:.
- fleet: not measured

### S-004: self-closed bracket group before a positional

- id: S-004
- looks like: |
      [-d] [-hr] [-s] [-V] DEVICE
- tools: sg_emc_trespass, scsi_ready, lzgrep, xzgrep, renice, scsi_readcap,
  scsi_start, scsi_stop, scsi_temperature
- handling: extract_positionals no longer reads the token right after a self-closed
  bracket group as that flag's own argument. Recovers DEVICE, sg3-utils's
  device+, PATTERN, priority and pid. Scoped to a tool's one primary labelled
  invocation line, not fleet-wide, because the unscoped version invented
  operands the existence oracle could not attest.
- fleet: fabrication count 130 to 124 tools on a full-PATH sweep, zero flags or
  subcommands lost, 2026-08-30

### S-005: docopt bracket-group flag row (LVM family)

- id: S-005
- looks like: |
        Check the consistency of volume group(s).
        vgck
      	[    --reportformat basic|json ]
      	[ COMMON_OPTIONS ]
      	[ VG|Tag ... ]
- tools: vgck, vgextend, vgrename, lvreduce, and the wider lv*/vg*/pv*
  family, lvextend
- handling: A whole physical line that is exactly one bracket group starting with a dash
  is a flag row, recognized by grammar::looks_like_bracket_flag_row, never
  folded into the general flag-start test because that would end lsof's own
  bracket continuation early. A bare tool-name line followed immediately by
  such a row also opens the usage block. Leading tabs now expand to the
  terminal tab stop so tab-indented rows measure deeper than a two-space
  heading; the same fix separately repaired a pre-existing defect in three
  squashfs-tools binaries and sotruss, where a deeply tab-indented description
  continuation starting with a dash was misread as a fabricated flag entry
  under raw character counting. A row whose alias run does not end at its
  first whitespace gap, ethtool's --all-groups | --groups form, is refused
  rather than merged. The family also writes one stanza per invocation form
  separated by a blank line; the usage block continues past the blank line
  into a later stanza only when the next stanza head repeats the tool's own
  name with a bare flag token or bracket-row evidence, recovering lvconvert's
  own 26 further stanzas that a blank line used to end the block on.
- fleet: 19 flags for vgck, 30 for vgextend, 21 for vgrename, about 1400 fleet-wide,
  2026-08-30

### S-006: abbreviation brackets glued onto a spelling

- id: S-006
- looks like: |
      OPTIONS := { -V[ersion] |
                    -s[tatistics] | -r[esolve] | -f[amily] inet|inet6|... }
- tools: ip
- handling: grammar::try_short/try_long recognize a bracket glued onto a run of one or
  more leading lowercase letters and read the whole word as one spelling, with
  abbrev recording how many leading characters the row displayed standalone. A
  value placeholder in upper or mixed case, or one opening with =, falls
  through untouched to ordinary value-spec grammar. Closes the old
  duplicate-short-flag collision between one-letter and multi-letter prefixes.
- fleet: not measured

### S-007: anchored value recovery on a run-mate row

- id: S-007
- looks like: |
      -h topic            show help
      -? topic            show help
      -help topic         show help
      --help topic        show help
- tools: ffplay, ffmpeg, ffprobe, byobu-disable, byobu-enable, bzmore,
  debconf-apt-progress, e4defrag, finalrd, iscsi_discovery, rust-gdbgui,
  unix_chkpwd, validlocale, xdg-user-dir
- handling: repair_single_dash_long_options rewrites -help's glued "elp" into the real
  spelling -help but clears its value, since the row's real value is already
  gone by then. recover_anchored_values restores it only when the raw document
  still contains "-help topic" as a literal phrase and a run-mate row already
  carries the value cleanly. It never folds the rows into one entity; a first
  version that did was reverted after false merges surfaced, see S-024.
- fleet: not measured

### S-008: single-dash long option collides with its double-dash twin

- id: S-008
- looks like: |
      -h, -help topic     show help
      --help topic        show help
- tools: ffplay, ffmpeg, ffprobe, jstack, jdb, jps, jrunscript, javap
- handling: Entity::long reported "-help" and "--help" as the same bare name "help", so
  merge_entity_bucket's short/long reconstruction kept only one dash count and
  silently dropped the other. The long-name key now carries dash count,
  L:1:help versus L:2:help, so the two spellings are never bucketed together
  unless a source genuinely repeats the identical spelling.
  A row of bare spellings joined by spaces, `-? -h --help -help`, keeps `-help`
  whole when a double-dash spelling of the same name is already in the run
  (`corpus/jstack/17`); any other single-dash word there still truncates.
- fleet: the space-joined run `-? -h --help -help` appears in 5 of 2271 swept PATH
  tools, jstack, jdb, jps, jrunscript and javap, 2026-11-02.

### S-009: layout-driven option table, column detected per block

- id: S-009
- looks like: |
      -v, --verbose    Enable verbose output
      -q, --quiet      Suppress output
- tools: unnamed
- handling: Lines are grouped by leading-whitespace runs and indentation depth so a
  short flag, long flag and description tokenize structurally regardless of
  exact spacing. The description column is detected once per block, not once
  per row, and applied to the whole block.
- fleet: not measured

### S-010: section headings preserved as Flag::group

- id: S-010
- looks like: |
       Main operation mode:
        -A, --catenate, --concatenate   append tar files to an archive
        -c, --create               create a new archive
- tools: tar, git
- handling: A heading is recognized by relative indentation, any line whose next
  non-blank neighbour is indented further introduces that neighbour's block,
  since real headings sit at no fixed column. tar groups 171 flags this way;
  git groups commands by task.
- fleet: not measured

### S-011: hanging-indent prose misread as a heading

- id: S-011
- looks like: |
      When a filename is '-', nano reads data
        from standard input.
- tools: nano, update-xmlcatalog, dpkg, gcc, lto-dump, objdump, arptables,
  fail2ban-client, wpa_cli, zic, bpfcc, jpackage, rg, pod2man
- handling: Three shapes share one remedy family. A sentence that ends on the promoted
  line, GNU argp's mandatory-arguments notice among them, is suppressed as a
  group label while its block parses unchanged; a colon-terminated heading
  that happens to read as a full sentence, such as gcc's, is left alone
  because it never ends in a full stop. A backslash-marked wrap,
  update-xmlcatalog's synopsis among 7 tools and 16 distinct lines, gets the
  same suppression, and a line after a backslash-ended line is never read as a
  flag row (jpackage's sample usages), and a deeper-indented line that ends
  in ` \` and carries a quoted argument is an example command inside a
  description, never a row (rg's `--colors 'path:none' \`), and a wrapped line
  that begins with a flag spelling and repeats the indent of the description
  line above it continues that description (rg's `-U/--multiline flag.`,
  pod2man's `--official below.`), and so does a flag-led example line
  deeper than the description line above it when that line ends in a colon
  and the example has no description column (rg's `--type-add
  'src:include:cpp,py,md'`). A sentence that continues onto the
  indented line is worse:
  dpkg's cross-reference sentence acquired both a fake section divider and a
  -f, --field option belonging to a different program, so the whole wrapped
  region is contained by a comma-terminated, multi-word, single-field line
  test and neither heading nor entries are recovered from it. A separate guard
  keeps an ordinary bug-report address sentence from opening this same
  containment fence on its own.
- fleet: 205 tools and 211 distinct tool-and-line pairs for the ended-sentence shape
  (56 inherit one GNU sentence, 13 another), 7 tools and 16 lines for the
  backslash shape, over 2301 frozen captures, 2026-08-30

### S-012: usage stanza labelled by its own description

- id: S-012
- looks like: |
        Start the lockspace of a shared VG in lvmlockd.
        vgchange --lockstart
      	[ -S|--select String ]
      	[ COMMON_OPTIONS ]
- tools: vgchange, and the wider lv*/vg*/pv* family
- handling: A multi-variant tool's own description sentence, not the invocation head
  line, becomes the flag group's label; the head line becomes a usage entry
  instead. The rule is anchored on the head being a recognized stanza head
  with exactly one bare flag token, and the sentence above it must be a lone,
  full-stop-terminated line of at least three words that is neither the tool's
  own name nor notation. With no such sentence the head-line label stands
  unchanged.
- fleet: not measured

### S-013: never invent subcommands from wrapped description lines

- id: S-013
- looks like: |
      -f, --format=FORMAT     archive format is FORMAT
                             FORMAT is one of the following:
                               gnu   GNU tar 1.13.x format
- tools: tar, dd, less, apt-get, git
- handling: A command block must be introduced by a recognized heading; layout alone is
  never sufficient evidence. A line at the description column with nothing at
  the name column is a continuation, never a new row. A candidate name must
  match a bare identifier shape, which is what refuses apt-get's own
  description paragraph (it previously fabricated the, information, about and
  them as subcommands). git's own command-group headings never say the word
  command themselves, so command mode is seeded from the leading blurb
  sentence that introduces them instead, never from the usage synopsis line's
  own COMMAND placeholder. tar previously gained 39 phantom subcommands, dd
  40, less 65, from wrapped continuation lines and enum values read as
  commands.
- fleet: not measured

### S-014: indented bare-word block as a flag's choices

- id: S-014
- looks like: |
        --format=FORMAT
            gnu
            oldgnu
            pax
            posix
- tools: tar, automake, cp, ffplay, nl
- handling: An indented list nested under a flag is that flag's choices, never
  subcommands. A per-value description, when the source documents one, is kept
  on the value rather than dropped, and a block with no plausible owning flag
  is dropped rather than guessed at. Ownership is proven only two ways, the
  heading names the flag's long spelling directly or the heading contains the
  flag's own value_name as a whole word (a one-character value name is
  excluded from the second proof, since no real placeholder is a single
  letter); automake's Warning categories heading and cp's VERSION_CONTROL
  block both name no flag literally and attach bare names only to the trailing
  flag as a base fallback, never a description. A row that opens
  `<type> ED.VAS.....` is an option of its own AVOptions section and never a
  choice (`corpus/ffplay/6.1.1-3ubuntu5-section-bound`), so `ffplay`'s
  AVFilter rows no longer become 1348 choices of libdc1394's `-framerate`.
  Inside a section headed `... AVOptions:` those rows are the section's own
  options: each is emitted as a dashless flag spelled as printed, grouped
  under the heading, with the deeper value rows as its choices
  (`corpus/ffplay/6.1.1-3ubuntu5-avfilter-options`). See S-025 for the still-open
  morphological-variant gap this leaves.
  A row of a proven owner's block that opens lowercase and carries capitals,
  `pBRE`, is a choice (`corpus/nl/9.4`); with no owner it is dropped, as the
  all-caps placeholders are.
- fleet: 1 of 2271 swept PATH tools moved (nl, `-b`), 2026-11-02. `-f` and `-h`
  take the same `STYLE` and stay without choices,
  since ownership goes to the first flag naming the value.

### S-015: described choice values in a scope-flag sub-table

- id: S-015
- looks like: |
      -flags             <flags>      ED.VAS..... (default 0)
           unaligned                    .D.V....... allow decoders to produce unaligned output
           gray                         ED.V....... only decode/encode grayscale
- tools: ffmpeg, ffplay
- handling: The row's `<type>` column is the flag's value, kept with its angle brackets as written (`corpus/ffplay/6.1.1-3ubuntu5-avoptions`). A row strictly deeper-indented than a flag row directly above it, whose name
  column is a bare dashless word separated by a genuine aligned column gap,
  attaches to that flag's choices as one described value. The scope-flag and
  numeric value columns stay inside the description unparsed; mandible does
  not model what they mean. This nests directly under the flag's own row with
  no heading of any kind governing it, so it is recognized entirely inside the
  flags-block scanner's own continuation handling rather than through the
  heading-block matcher. A flag row's own `<type> ED.VAS.....` prefix
  (`recover_avoption_type_column`,
  `corpus/ffplay/6.1.1-3ubuntu5-avoptions`) makes `<type>` the value name
  and drops the capability column from the flag row's description: the
  column is a fixed-position bitmask the help never explains (no legend
  in the output), and it is kept on the described choice rows beneath. A
  row whose only text is the column keeps it as the description
  (`corpus/ffplay/6.1.1-3ubuntu5-capability-only`).
- fleet: moved ffplay, ffmpeg and ffprobe, 0 flag-count, subcommand-count and positional losses on a full-`PATH` sweep-diff of 2270 tools, 2026-10-03, nine controls byte-identical. Every AVOptions row carries `<type>` as its value name; the 26 `ffplay` rows whose description was only the capability column now have none.

### S-016: headingless invocation table naming the tool itself

- id: S-016
- looks like: |
          btrfs balance start [options] <path>
              Balance chunks across the devices
          btrfs device add [options] <device> [<device>...] <path>
- tools: btrfs
- handling: scan_headingless_invocation_table admits a run of rows only when there are
  at least two name-row and deeper-description-row pairs, every row starts
  with the tool's own name at a word boundary, every emitted name is checked
  to occur literally in the raw text, and only the leading run of name-shaped
  tokens after the tool's name contributes. Emission goes two levels deep.
  Every produced node is invocation_attested true, heading_attested false.
  The wrapped rest of a row's form (lines opening like synopsis, or any line
  while a bracket the form opened is unclosed) is the form, never its
  description; it is kept as the usage of the row's last named command.
- fleet: not measured

### S-017: headed command table with a non-standard separator

- id: S-017
- looks like: |
        status [verbose] = get current WPA/EAPOL/EAP status
        ifname = get current interface name
- tools: wpa_cli, apt-ftparchive, fail2ban-client, trash-put, wpa_supplicant
- handling: scan_bare_command_table reads a row's name as only its leading name-shaped
  token, never a run. A " = " separator, found the same way as " - ", gives
  the description; its absence leaves the node honestly undescribed. Refused
  outright if any row in the block has a real column gap or a " - " separator,
  so it never competes with an already-working shape. It is gated on the
  current heading's own text mentioning command rather than an inherited
  sticky mode, since a wrapped description continuation under
  fail2ban-client's own real table once fabricated of, the, restarting and
  option as subcommands, and it requires distinct qualifying names rather than
  raw rows, since trash-put's own worked example repeats one program's name
  twice. Every recovered row is invocation_attested, never heading_attested,
  since these tables belong to daemon-control clients whose commands are
  runtime control verbs that a probe could act on rather than argv
  subcommands.
- fleet: not measured

### S-018: heading sharing its own physical line with the first row

- id: S-018
- looks like: |
      Commands: packages binarypath [overridefile [pathprefix]]
                sources srcpath [overridefile [pathprefix]]
- tools: apt-ftparchive
- handling: split_heading_inline_row recovers this special case, using
  is_section_heading_line to tell a real if unconventional heading label from
  an ordinary sentence merely ending in a colon. Without the split, this text
  became part of the heading string itself and the tool reported zero
  subcommands. The heading is split at its colon into a label and a trailing
  row inserted as the first command-table entry; rows are single-spaced, not
  column-aligned, so only a recognized heading and a name-shaped leading token
  confirm the trailing text is a real row.
- fleet: not measured

### S-019: pseudo-heading rewind inside a sticky command block

- id: S-019
- looks like: |
      Command:
        start   Starts Fail2ban server
      of the jails, restarting is not needed
- tools: fail2ban-client, trash-put
- handling: A wrapped description continuation, once command_mode is stuck on from an
  earlier real heading, can pass every row guard by shape alone. Gated on the
  current heading itself mentioning command(s) rather than on an inherited
  mode, and on the count of distinct qualifying names, not raw qualifying
  rows, since trash-put's worked example repeats one program name twice.
- fleet: not measured

### S-020: modifier table (letter glued to an operation)

- id: S-020
- looks like: |
      [d] - delete file(s) from the archive
      [r] - replace existing or insert new file(s) into the archive
      [v] - verbosely list files processed
- tools: ar, llvm-ar
- handling: Keyed on the row, never the heading, since ar's own modifier heading also
  contains the word command and would otherwise be sent down the subcommand
  path. A modifier row opens a bracket, closes it on the same line, holds
  exactly one ASCII letter, optionally an operand, then an explicit separator
  and a description. A digit or a bare single space is refused, which keeps
  pygettext3's numbered footnotes out.
- fleet: 2301 frozen captures checked, only pygettext3 near-miss, 2026-08-30

### S-021: argfile row (@<file>)

- id: S-021
- looks like: |
      @file              Read command-line options from file
- tools: ar, nm, objdump, readelf, size, addr2line, as, ld, ranlib, llvm-ar, jmod,
  jlink
- handling: Recognized by shape, an @ glued to a bracketed placeholder or an
  all-uppercase word at the row's own name column, never by tool name. Becomes
  the argfile sigil flag rather than being left unemitted, which is what
  happened before: the row safely ended a flags block but produced no entity
  at all.
- fleet: not measured

### S-022: "operations" heading recognized like commands

- id: S-022
- looks like: |
      OPERATIONS:
        d - delete [files] from the archive
        m[abi] - move [files] in the archive
- tools: llvm-ar, jmod, mount, ar, automake-1.16
- handling: Rule 1's heading vocabulary is extended to recognize a heading mentioning
  operation or operations as a whole word, the same footing as
  command(s)/subcommand(s), for heading recognition only. Does not seed the
  prose-triggered command_mode chain, since the word appears in ordinary
  description prose across 141 tools. Mount's own Operations: heading
  introduces an ordinary flags table, so the flags-block recognizer must claim
  it first before this heading test is ever consulted, the same order ar's own
  commands-worded modifier heading already relies on. Recovered operations are
  heading_attested true.
- fleet: 22 tools carry such a heading, 20 are ordinary flag tables, 2 are genuine
  operation tables, 2026-08-30

### S-023: environment variable section

- id: S-023
- looks like: |
      ENVIRONMENT:
          BPFTRACE_STRLEN     [default: 64]
              bpftrace string size
- tools: bpftrace, node, nodejs, sqfstar
- handling: Heading-keyed, never row-keyed, the opposite choice from the modifier table,
  because a bare identifier and description is not distinguishable from an
  ordinary settings table without the heading's own evidence. Recognized only
  when a heading reduces to exactly environment, environment variable, or
  environment variables. The row floor is one, not two, since the heading is
  already positive evidence.
- fleet: 57 tool directories, 2301 frozen captures, 2026-08-30

### S-024: alias-run fold has no safe discriminator

- id: S-024
- looks like: |
      -w    Ignored.
      -X    Ignored.
- tools: as, lto-dump, sysctl, mkfs.bfs, llvm-size-18
- handling: Adjacent single-spelling rows with identical description, value and at most
  one long-like name still fabricate merges. Repeat count of the shared
  description does not discriminate: lto-dump's "[disabled]" repeats 505 times
  in one document and several genuine aliases sit at the same repeat count as
  the fabrications. Withdrawn; only the narrower anchored value recovery
  (S-007) shipped. Needs an axis other than description equality.
- fleet: 505 rows in one document, 2026-08-31

### S-025: choices-block ownership by morphological variant

- id: S-025
- looks like: |
      -W, --warnings=CATEGORY
      Warning categories include:
- tools: automake, cp, install, ln, mv
- handling: A heading's choices attach only when the heading literally names the flag or
  contains its value_name as a whole word. "categories" does not equal
  CATEGORY, so automake's block and the cp/install/ln/mv backup-control block
  stay unattached and render as before. A stem or plural rule needs a fleet
  measurement of its false-positive cost before it can be admitted.
- fleet: not measured, 2026-08-31

### S-026: list row naming independent options, read as one alias

- id: S-026
- looks like: |
      -h|--help|-b|-S|-t|-T|-l
- tools: ld, socat-mux
- handling: A row's own grammar says alias list, so it reads as one multi-spelling
  entity, but the tool means any of these independent flags. No shape-level
  evidence distinguishes the two readings from an ordinary -h|--help pair.
  Accepted as a faithful reading of the row grammar; a fix needs evidence
  outside the row itself.
- fleet: not measured, 2026-08-31

### S-027: wrapped description starting with a dash-led word

- id: S-027
- looks like: |
      Use dpkg with -b, --build, -c, --contents,
      -e, --control, -x, --extract, -f, --field,
      ... on archives (type dpkg-deb --help).
- tools: zgrep, resolvconf, jpackage, dpkg
- handling: A dash-led line at its paragraph's own indent now reads as prose, not a
  flag row, when the previous physical line is non-blank, not sentence-final,
  and prose, and the candidate carries no description column. The rule
  cascades, so a comma list wrapping across several dash-led lines reads as
  one continuation. dpkg's hanging-indent wrap stays on the separate S-011
  remedy. The recovered paragraph is appended to the node description so the
  sentence still reaches the tree.
- fleet: detector fires on 21 tools, 26 flags, over a 2318-tool sweep,
  2026-09-03. Quotable as calibrated: zgrep and resolvconf now carry human
  verdicts, the detector fires on both, and it stays silent on all 39
  judged-correct tools that have a fixture.

### S-028: smaller unshipped defects

- id: S-028
- looks like: |
      ffplay --help (11k lines)
- tools: ffplay, ffmpeg, as
- handling: ffplay's --help parses in about 3.3s in debug builds, over the corpus
  runner's 100ms advisory ceiling, non-failing. The contract schema gap is
  closed: must_describe asserts a flag's description text, and
  corpus/jmod/17.0.20 uses it so that recovery is no longer guarded only by
  the snapshot. is_value_spec_token accepts an all-uppercase
  prose word as a value name, documented in tests, unobserved in the fleet.
  as-style =WORD placeholder-word choices are still read as choices, not
  alternative placeholders. Both remaining items need a fleet measurement of
  their false-positive cost before a rule can be admitted.
- fleet: not measured, 2026-08-31

### S-029: stderr-only help behind a decorator banner

- id: S-029
- looks like: |
      ------> --help <------
- tools: bzless (delegates to bzip2's own --help on stderr)
- handling: stdout carries only the decorator banner, read as one garbage flag with
  long="----". The real flag table lives on stderr and is not parsed at all;
  no flag currently has long=="help". Left broken on purpose.
- fleet: not measured

### S-030: flag and value glued on one physical line, two flags lost

- id: S-030
- looks like: |
      -u <username> -p <password>
- tools: pastebinit
- handling: The whole line becomes one entry, short='u', value_name='<username>',
  description='-p <password>'; -p is dropped as its own flag entirely,
  swallowed as literal description text on -u. Left broken.
- fleet: not measured

### S-031: capitalized description word read as a fabricated value

- id: S-031
- looks like: |
      -l List all supported pastebins
      --md5 Control MD5 generation
- tools: pastebinit, apt-ftparchive, lsof, readelf, llvm-objcopy-18
- handling: find_sentence_start_gap recognizes a bare boolean flag followed directly by
  its description, so the description's own leading capitalized word, List,
  Print, Control, is read as prose rather than a fabricated required value.
  Originally written for apt-ftparchive's --md5 row and later found to already
  cover pastebinit's own rows.
  A lone row of a column-aligned block (lsof's `-T fqs TCP/TPI Fl,Q,St (s) info`)
  splits after its one lowercase value when a capital-led description follows
  (find_column_block_value_gap).
  A capitalised word followed by a lowercase word, right after the
  spellings, opens the description even when a later `]` would end the
  spec first (readelf `-T --silent-truncation If a symbol name is
  truncated, do not add [...] suffix`); a value followed by a bracket stays
  a value (`-f File [args]`).
- fleet: not measured

### S-032: whole usage block with no per-flag table at all

- id: S-032
- looks like: |
      pptpsetup --create tunnel_name --server address
          --username name --password password
          [--encrypt] [--start]
- tools: pptpsetup
- handling: The block spans multiple lines with no per-flag table, only a trailing
  bullet list of prose descriptions in invocation order with no flag names
  repeated. Only one of seven documented flags survives. Distinct from the
  bare-block-extent defect (S-033): here no usage block is ever opened at all.
  Left broken.
- fleet: not measured

### S-033: bare-word operand block runs through trailing flag rows

- id: S-033
- looks like: |
      where:
        bpt=BPT            block size
        --progress
        --verify
- tools: sg_dd
- handling: bare_block_end now ends a bare-word operand block before flag-shaped rows at
  the same indent, instead of running through them and turning six real flags
  into meaningless choices. The second synopsis paragraph after a blank line
  still is not read as usage at all, a separate, unfixed singleton.
- fleet: not measured

### S-034: two-character bundled short flag below the cluster floor

- id: S-034
- looks like: |
      -I certificate_identity -s ca_key [-hU] ...
- tools: ssh-keygen, umount, ssh-agent, lessecho, mandoc, psfxtable, rpcgen,
  sg_map, which, xxd
- handling: grammar::MIN_CLUSTER_MEMBERS is 3, so a two-character bundle like -hU is
  left alone: -U reads as a fabricated required value on -h. About half of the
  fleet's two-character population are genuine collapses like this one; the
  other half are correct multi-character single-dash flags such as rpcgen -Ss
  or xxd -ps, and nothing about shape alone separates the two halves. Left
  broken deliberately, the fix's documented lower bound, except where the
  usage block itself vouches (S-242).
- fleet: not measured

### S-035: repeated-letter and glued single-dash long option

- id: S-035
- looks like: |
      -vv    print more debugging output
      -help  show this help
- tools: killsnoop.bt, opensnoop.bt, naptime.bt, tcpaccept.bt,
  threadsnoop.bt, qemu-arm64-static, bpftrace, ntfsfallocate, lessecho,
  dbiprof, gcc, cpp, ffplay, ffprobe, rpcgen, Ghostscript, grub-file, icupkg,
  iscsistart, llvm-jitlink-18, Xvfb
- handling: A rewritten `-cc int` row of a single-dash table keeps its spaced value (`corpus/Xvfb/audit-seed`). repair_single_dash_long_options rewrites a short flag plus a glued run, like
  -h plus "elp", into the real single-dash spelling. A repeated-letter form
  like -vv becomes long=="vv", single_dash==true, no value, rather than
  short='v' with value_name='v'. The bare boolean the repair reads as
  evidence, -v, -d or -k, is asserted alongside it since the repair must not
  consume it. The rewrite requires an option-table source, a bare short flag
  with a required value, a name-shaped lowercase swallowed tail at least two
  characters long, and the reconstructed token occurring glued in the tool's
  own raw text; lessecho's genuine -nn flag is left alone because lessecho
  never writes a bare -n on its own row to serve as evidence.
- fleet: 11 rows recovered for qemu-arm64-static alone; fleet-wide 132 tools and 8784
  flags (17.6 percent of every flag extracted), underscore admission moves 17
  more tools and 604 flag spellings, 2254 tools swept on aarch64 Ubuntu 24.04;
  repeated-letter form separately measured at 6 of 94 seed-2 audit verdicts

### S-036: three flag-description pairs packed on one physical line

- id: S-036
- looks like: |
        -?|-h list help          -a AND selections (OR)     -b avoid kernel blocks
        -c c  cmd c ^c /c/[bix]  +c w  COMMAND width (9)    +d s  dir s files
- tools: lsof, unzip, infocmp, zipinfo, nano, arptables, patch, awk,
  debconf, thin_metadata_size
- handling: block_is_multi_column/fields_in_line detect a block's own column count from
  recurring flag-shaped cells at the same character offset across three or
  more rows, then split each row into its real per-flag pairs. Previously the
  generic parser detected only one description column and swallowed the rest
  of the line into the first flag's description at full confidence. A field
  that carries no real description text yet stays open across further
  flag-shaped cells, which keeps an alias pair like nano's short and long
  spelling together and protects arptables's lowercase value placeholder from
  being read as a second, fabricated flag.
  A cell led by `+word` or the bare `--` is a cell like any other
  (`layout.rs::fields_in_line`); a `+word` cell in a block proven
  multi-column by its recurring alignment is a plus-sigil spelling (S-163),
  the alignment being its evidence. Each cell's own value placeholder is
  split off its description: a leading bracketed placeholder always
  (`-K [i] list|(i)gn tasKs`), a lone bare word when a description cell of
  its own follows in the row (`-c c  cmd c ^c /c/[bix]`, `+c w  COMMAND
  width (9)`). A `+`-led cell right after a still-bare plus-or-minus token
  (S-086) is that token's per-polarity description, never its alias. A row
  indented under the row above whose first cell opens at a recurring
  column of its block is a row of its own (`+m [m]` under `+|-L [l]`'s
  line), not a continuation. A row with a single field takes the ordinary
  splitter. Open: the second `-T fqs TCP/TPI Fl,Q,St (s) info` row keeps
  `fqs` and drops the rest of its text, a pre-existing ordinary-splitter
  gap (a spec's unconsumed remainder is not moved to the description).
- fleet: 5 flags recovered (-a -b -l -t -v), 2026-08-30; full-PATH sweep-diff of 2270 tools against the
  build before this fix, 2026-10-03: 0 flags lost anywhere, 8
  flags gained on lsof (40 to 48); field-level changes on infocmp, lsof,
  unzip and zipinfo (value placeholders moved out of descriptions), every
  one read against the tool's own help. A bare `--` cell is a flag only
  where one row of the block carries it (`dash_cells_are_flags`):
  pppoe-discovery and ssh-copy-id use a column of `--` separators and
  stay as they were

### S-037: usage synopsis wraps at the marker's own indent, not a hanging indent

- id: S-037
- looks like: |
       usage: [-?abhKlnNoOPRtUvVX] [+|-c c] [+|-d s] [+D D] [+|-E] [+|-e s] [+|-f[gG]]
       [-F [f]] [-g [s]] [-i [i]] [+|-L [l]] [+m [m]] [+|-M] [-o [o]] [-p s]
       [+|-r [t]] [-s [p:s]] [-S [t]] [-T [t]] [-u s] [+|-w] [-x [fl]] [--] [names]
- tools: lsof, du, expand, grub-set-default, lzless, sbverify, sha1sum
- handling: Every continuation line sits at the same column as the usage: marker itself,
  not further indented the way git's wrap is. Reading continuation purely by
  "more indented than the block's base indent" treated this as the block
  already having ended, silently dropping six flags documented only in these
  lines. du's own block instead ends with an ordinary prose sentence at that
  same column with no blank separator, so a line at or below the base indent
  continues the block only when it still reads as usage grammar, opening with
  a bracket, angle bracket or brace delimiter.
- fleet: 27 to 21 flags lost by the earlier defect, then recovered, 2026-08-30

### S-038: alias separator swallowed into the value placeholder

- id: S-038
- looks like: |
      -p PID, --pid PID  trace this PID only
      --count=OC|-c OC
- tools: filegone-bpfcc, gethostlatency-bpfcc, sg_sanitize
- handling: grammar::alias_continues resumes an alias run past the value spec, so an
  argparse-style "-p PID, --pid PID" row yields short, long and value_name
  correctly instead of leaking the comma into the placeholder and dropping
  --pid. sg3_utils's own "--count=OC|-c OC" form, long first, joined with =,
  is the same family's second arm and is fixed the same way, short='c',
  long='count', value_name='OC'.
- fleet: not measured

### S-039: getopt error line on stderr misread as description

- id: S-039
- looks like: |
      unknown option -- -
- tools: ssh-keygen, c_rehash, myisamlog, ping, nginx, sshd, and all fifteen
  probed xfs_* tools, arptables-nft-save, arptables-save, byobu-quiet,
  byobu-silent, cgi-fcgi, cpgr, cppw, debugfs, delv, dumpe2fs,
  ebtables-nft-save, ebtables-save, filan, ip6tables-legacy-save,
  ip6tables-nft-save, ip6tables-save, iptables-legacy-save, iptables-nft-save,
  iptables-save, lvmdump, mkfs.xfs, mytop, nfsconf, nslookup, nsupdate,
  ntfstruncate, pppoe-discovery, procan, prtstat, resize2fs, rsyslogd,
  socat-broker.sh, socat-chain.sh, socat1, tnftp, xfs_rtcp, zipdetails,
  debconf-copydb, mke2fs, ping4, ping6, sftp, slogin, ssh-copy-id, ssh-keyscan
- handling: is_option_error_line/is_option_error_paragraph recognize the tool's own
  getopt complaint about the --help probe and drop it rather than surface it
  as the tool's description. When it was the only leading paragraph, the
  description field is now honestly absent rather than replaced with something
  else. Every line in the paragraph must match one of four conventional
  complaint phrases or busybox's own fixed usage-error sentence, and the
  predicate is allowed to drop the tool's only leading paragraph since a
  complaint is never a real description regardless of what else is available.
- fleet: 116 tools changed, 52 tools measured and excluded, 2301 frozen captures,
  2026-08-22

### S-040: bare-token walk swallows a mandatory flag's own value

- id: S-040
- looks like: |
      ssh-keygen -D pkcs11
      ssh-keygen -M generate
- tools: ssh-keygen, ip6tables
- handling: extract_usage_flags's bare-token walk used to read a mandatory, unbracketed
  flag's own value word as an unrelated, silently-dropped bare token, so the
  flag looked like a boolean it is not. Fixed so -D, -F, -I, -M, -R, -r and -s
  all carry their real, documented value.
- fleet: not measured

### S-041: bracketed optional operand never becomes a positional

- id: S-041
- looks like: |
      Usage: /usr/bin/bashbug [--help] [--version] [bug-report-email-address]
      usage: lessecho [-ox] ... [-a] file ...
- tools: bashbug, lessecho, vim.basic, loadkeys, xargs, mt, getent, setmetamode, cpio, info, libtool, ld.so, kernel-install
- handling: An operand named only inside a bracket group at the tail of a usage line is
  not extracted as a positional; the tree currently carries no positionals at
  all for these tools even though the operand is real and documented. Fixed
  for two sub-shapes: the repeat dots after an option placeholder
  (`[option...]`, `[option(s)]`) no longer block the recovery, so
  `[mapfile...]` reaches the tree; and an ALL-CAPS operand may contain a
  hyphen (`[INITIAL-ARGS]...`), refused when its last word is an option word
  (`SHORT-OPTION`), when the line holds no `[`, `<` or `{`, or when it sits in
  prose of three or more lowercase words. Open for the rest.
- fleet: detector fires on 150 tools, 150 flags, over a 2318-tool sweep,
  2026-09-03, down from 194 before the single-line synopsis repair.
  Calibrated and passing: 3 of 3 labelled members detected, 0 false alarms
  on seed 4.

### S-042: BNF production heading sharing its own row (iproute2 family)

- id: S-042
- looks like: |
      where  OBJECT := { address | addrlabel | amt | fou | help | ila | ioam | l2tp |
             OPTIONS := { -V[ersion] | -s[tatistics] | -d[etails] | -r[esolve] |
- tools: ip, vdpa, bridge, dcb, devlink, rdma, delv, mariadb-admin,
  swift-recon-cron, whiptail
- handling: A column-0 line carrying a bare colon-equals is recognized as a grammar
  production rather than description prose. The iproute2 family also glues its
  heading to the first row with this same operator instead of a column gap, so
  the split rule accepts the operator as an alternative to a column gap once
  the remainder still looks like a flag. A bracket-only rule with no operator
  requirement would match 36 tools, most of them false positives such as
  pkgdata's parenthetical aside.
- fleet: 6 tools regain their first OPTIONS row, a 7th (ss) recovers nothing since
  its productions open on bare words, not dated

### S-043: BNF alternation row grammar (iproute2 OPTIONS block)

- id: S-043
- looks like: |
      OPTIONS := [ -V | --Version | -i | --iec | -j | --json
                 | -N | --Numeric | -p | --pretty
                 | -s | --statistics | -v | --verbose]
- tools: ip, vdpa, bridge, rdma, devlink, dcb
- handling: One physical row can list several distinct flags separated by pipes, and a
  wrapped continuation line can open on the pipe operator itself rather than
  repeating a spelling. Every segment must parse cleanly alone or the whole
  row is refused. An enclosing group's own closing bracket can land glued onto
  the last alternative and is stripped only when no matching opener exists
  earlier in the segment. All of this is gated on the block's heading already
  being a recognized BNF production, since a plain pipe is an ordinary alias
  separator elsewhere.
- fleet: 8 tools outside the iproute2 family regressed before this gate existed
  (btrfsck, dpkg, mkfs.btrfs, pvchange, sg_get_config, sg_write_x,
  update-java-alternatives, vgchange)

### S-044: positional row opens an options table

- id: S-044
- looks like: |
       <pid> [...]            send signal to every <pid> listed
       -q, --queue <value>    integer value to be sent with the signal
- tools: kill
- handling: A flags block may open with a positional row instead of a flag row. Deciding
  flags versus bare words from the first row alone sent the whole block down
  the wrong path and kill reported zero flags. The parser now recovers six
  fully described flags from the same document.
- fleet: not measured

### S-045: mixed-depth flags block with a dash-led continuation

- id: S-045
- looks like: |
      no verbatim excerpt in source
- tools: tar
- handling: Real help output can mix two entry depths in one block, a short and long
  flag at one column and a long-only flag deeper. The parser tracks the
  shallowest entry seen so far rather than a single shared indent floor. A
  deeply indented dash-led continuation line, such as tar's own wrapped
  --occurrence description, still counts as a continuation rather than a new
  entry.
- fleet: not measured

### S-046: leading non-flag rows budget before the first flag

- id: S-046
- looks like: |
      no verbatim excerpt in source
- tools: ar
- handling: A flags block may open with a few rows that are neither flags nor bare
  command names, such as ar's own bracketed modifier tokens. A bounded number
  of such rows may be skipped before the first real flag row, deliberately
  capped so looking for flags never becomes guessing.
- fleet: not measured

### S-047: packed flag rows with operand tokens and no description

- id: S-047
- looks like: |
      -amin N -anewer FILE -atime N -cmin N -cnewer FILE -context CONTEXT
      -exec COMMAND ; -exec COMMAND {} + -ok COMMAND ;
- tools: find
- handling: Several bare flag entries with operand tokens but no descriptions appear
  packed on one physical line, GNU find's Tests, Actions and Normal options
  tables being the clearest case. The whole block must split cleanly this way
  and at least one line must carry two or more entries before any line is
  treated as this shape. A token that is neither a new entry opener nor a
  recognized operand refuses the whole line rather than guessing a boundary.
- fleet: not measured

### S-048: value placeholder wraps mid-word onto the next line

- id: S-048
- looks like: |
      --target-platform <String: target-
        platform>
- tools: jmod, msgcat, msgcomm
- handling: A flag's value placeholder can wrap mid-word onto the next physical line.
  The parser joins such a continuation into the value name rather than the
  description, detected by an unclosed angle bracket that opens only at a
  token boundary. msgcat's own short flag spelled with a literal angle bracket
  glued onto the dash is not mistaken for an open placeholder.
- fleet: not measured

### S-049: equals-prefixed enumerated value sub-row

- id: S-049
- looks like: |
      =default            -   default
      =gnu            -   gnu
- tools: llvm-ar
- handling: A continuation line opening with an equals sign followed by a bare word
  names one of the flag's possible values rather than more description text.
  These route into the flag's choices list; the text after the `-` separator
  is the choice's description (S-233).
- fleet: not measured, llvm-ar is the only tool observed opening a continuation line
  this way

### S-050: deeper-indented command table follows a flags block

- id: S-050
- looks like: |
        --version         print version string

          btrfs balance start [options] <path>
              Balance chunks across the devices
- tools: btrfs
- handling: A flags block can be followed by a deeper-indented command table whose rows
  are not that block's continuation. Indentation alone cannot distinguish this
  from an ordinary wrapped description, so at least two repeating
  name-and-description rows are required before a deeper run is treated as a
  separate table.
- fleet: not measured

### S-051: flag row ends in a colon, value list is its whole description

- id: S-051
- looks like: |
      --strip=[none|crc|unsafe|unused]:
          none (default): Retain all chunks.
          crc: Remove chunks with a bad CRC.
- tools: pngfix, pod2man
- handling: A flag row ending in a colon with nothing else means everything one indent
  deeper is that flag's only description, often a value-choice or keyword
  list. The nested-command-table detector would otherwise misread this wrapped
  explanation as a separate table and delete the whole description; that break
  is refused whenever the entry row itself carries no description of its own.
  Neither name starts with the tool's own name, so the headingless invocation
  table recognizer never reaches them either.
- fleet: not measured

### S-052: headingless flags block

- id: S-052
- looks like: |
      no verbatim excerpt in source
- tools: sed
- handling: A tool's help output can open its flags directly with no Options or Flags
  heading line at all; the current line already looks like a flag entry, so
  the block is scanned in place. Recovery is refused when something
  heading-shaped sits directly above the first flag row, which keeps a worked
  example's own Input:/Output: labels from being reopened as a real flags
  section.
- fleet: not measured

### S-053: dash-separated bare-word command entry

- id: S-053
- looks like: |
      update - Retrieve new lists of packages
- tools: apt-get, aarch64-linux-gnu-ar, aarch64-linux-gnu-gcc-ar
- handling: A bare-word command table can separate name from description with a
  space-dash-space run instead of a column gap. The ordinary column gap is
  tried first and this fallback only applies when no column gap exists, so a
  tool already using column alignment is unaffected. A name's own internal
  hyphens never match, since they lack a space on at least one side.
- fleet: not measured

### S-054: synonym column instead of a description

- id: S-054
- looks like: |
      no verbatim excerpt in source
- tools: awk
- handling: Some tools lay out a second column naming an equivalent flag spelling rather
  than a description, such as awk's POSIX short options beside their GNU long
  equivalents. A lone dash-led token with no other words is treated as a
  synonym, not a description, so the parser reports no description rather than
  fabricating one.
- fleet: not measured, would otherwise have reported 28 flags fully described before
  the guard

### S-055: tab-separated column gap

- id: S-055
- looks like: |
      --list-enrolled				List the enrolled keys
- tools: mokutil
- handling: A table can separate its columns with a single tab rather than two or more
  spaces. Any run containing a tab is treated as a column gap on its own,
  since a tab already advances further than the minimum space run required.
  mokutil reported 38 flags with zero described before this rule.
- fleet: not measured fleet-wide, mokutil measured at 38 flags, 0 described, before
  the fix

### S-056: single space after an unpadded long flag falls back to a boundary split

- id: S-056
- looks like: |
         --abstract-unix-socket <path> Connect via abstract Unix domain socket
      -a, --append      Append to target file when uploading
- tools: curl
- handling: Some tools right-pad short specs to a fixed width but run only a single
  space after a long one. The parser splits right after the closing bracket or
  angle bracket of a value placeholder when exactly one space and further
  content follow it.
- fleet: not measured fleet-wide, curl --help all measured at roughly 25 percent
  described before the fix

### S-057: equals sign as the description separator

- id: S-057
- looks like: |
      --verbose = be verbose
      -b = optional bridge interface name
      --root  = the root XML catalog
- tools: update-xmlcatalog, wpa_supplicant
- handling: A flag row can separate its spec from its description with a lone equals
  sign standing alone between whitespace, with no aligned column anywhere.
  Every token before the separator must be spec-shaped, then the leading
  equals and its following space are stripped from the recovered description.
- fleet: not measured fleet-wide, wpa_supplicant's roughly 28 flags measured at about
  9 percent parsed before the fix

### S-058: dash-token separator after a glued equals value

- id: S-058
- looks like: |
      --target=BFDNAME - specify the target object format as BFDNAME
- tools: ar, llc-18, opt-18, bugpoint-18
- handling: A value can be glued onto the flag with an equals sign, leaving no bracket
  and a lowercase description a sentence-start test would not catch. The
  parser finds an isolated dash token standing alone between whitespace and
  requires every preceding token to be spec-shaped, so a bare lowercase prose
  word after the spec never opens this fallback.
- fleet: not measured

### S-059: bracketed operand inside a dash-led bare-word row

- id: S-059
- looks like: |
      d - delete [files] from the archive
- tools: llvm-ar
- handling: An operand placeholder inside a dash-separated bare-word row can be mistaken
  for a flag row's own trailing value boundary. This boundary rule requires
  the line to start with a dash before applying, so an operations table row
  naming a bracketed operand is not split apart at the bracket and dropped.
  Cost llvm-ar-18 six operation entries before the guard existed.
- fleet: not measured

### S-060: usage-synopsis word standing in for the option list

- id: S-060
- looks like: |
      no verbatim excerpt in source
- tools: tar, pkgconf, dpkg-statoverride, vim, git, dmsetup
- handling: A usage synopsis can name its own option list with a word such as options or
  arguments rather than naming a real operand. A short fixed list of such
  words is excluded from becoming a fabricated positional. The list
  deliberately omits args and arg, since git and other tools use those words
  as genuine forwarded operands. A command-table row that owns no flag
  keeps the word as an optional operand, since there is no option list for
  it to stand for (`stats <command> [<options>] [<device>...]`,
  `corpus/dmsetup/1.02.185-create-stats`).
- fleet: not measured, vim anchor case confirmed with the maintainer, 2026-08-13.
  Flagless-row rule: a sweep of the 192 tools with an indented row naming an
  option-list word moved `dmsetup` alone.

### S-061: continuation line too deep for a new flag entry

- id: S-061
- looks like: |
        -X, --gxditview[=RESOLUTION]   use groff and display through gxditview
                                   (X11):
                                   -X = -TX75, -X100 = -TX100
- tools: man
- handling: A continuation line can sit far past the tolerance for a new flag entry and
  is read as an ordinary continuation, joined verbatim into the description
  above it, even though its own text would otherwise qualify for a
  separator-based split. It is never offered to any gap-finder, since the
  block-level continuation rule already claimed it first.
- fleet: not measured

### S-062: heading shares its physical line with the first flag row

- id: S-062
- looks like: |
      Options:  -h, --help                    print this message
                -V, --version                 print the program version
- tools: uconv, zipinfo, delv, mariadb-admin, swift-recon-cron, whiptail
- handling: A section heading and the first row of its table can share one physical
  line. Splitting recognizes a real column gap after the label with the
  remainder looking like a flag, replacing the earlier behaviour of promoting
  the whole line to a heading and losing the first flag under any spelling.
- fleet: 2 tools lose exactly this row over 2301 frozen captures; a heading followed
  by any column gap matches 12 tools, the other 10 being second heading
  columns or wrapped prose

### S-063: dash-underline column header row

- id: S-063
- looks like: |
      ------  -----------
- tools: jmod
- handling: A table can carry its own decorative column-underline row made of nothing
  but dashes and whitespace. Each whitespace-delimited run is recognized as
  its own dash-underline token so the row never carries literal dashes into a
  flag's group label.
- fleet: not measured

### S-064: decorative dash-bracketed divider heading

- id: S-064
- looks like: |
      ------- Listing options -------
- tools: tree
- handling: A section divider can be written as a dash run, a plain-word label and
  another dash run, with no trailing colon. It is dropped honestly rather than
  turned into a real group label, and the same shape is also refused as a
  genuine usage continuation. tree itself carries seven such headings.
- fleet: not measured

### S-065: same-indent word grid of bare command names

- id: S-065
- looks like: |
      Standard commands
      asn1parse       ca              ciphers         cmp
      cms             crl             crl2pkcs7       dgst
- tools: openssl
- handling: Some tools list their subcommands as a same-indent grid of bare names with
  no descriptions, openssl writing this to stderr with no Usage line or
  indentation. Starting a grid requires at least three aligned columns
  separated by a run of two or more spaces, since a wrapped prose paragraph
  separates its words with exactly one space. apt-get's own description
  paragraph was read as seven fabricated subcommands before this rule.
- fleet: not measured

### S-066: rendered man page instead of ordinary help output

- id: S-066
- looks like: |
      GIT-BISECT(1)    Git Manual    GIT-BISECT(1)
- tools: git, byobu, byobu-screen, byobu-tmux, git-receive-pack, git-upload-archive,
  git-upload-pack
- handling: A rendered man page carries the identical name-and-section title at both
  margins of its first line with a centred title between them, recognized as a
  property of the roff output format rather than any tool. On a subcommand
  path the parser falls back to the short -h flag instead, recovering an
  ordinary option table for most of git's own subcommands this way. The same
  behaviour at a tool's own root is deliberately left alone, and man page
  prose read as commands once fabricated git bisect's own follows, testing,
  command and skipped subcommands.
- fleet: 6 named root-level binaries checked, not otherwise dated

### S-067: generic Options/Flags heading suppressed as a duplicate label

- id: S-067
- looks like: |
      no verbatim excerpt in source
- tools: gh, tar
- handling: A heading that only says Options or Flags subdivides nothing and would
  otherwise render the same label twice in a row. A short fixed list of such
  generic labels is suppressed from becoming a flag's group, while a genuinely
  descriptive heading such as tar's Main operation mode is kept, since it
  subdivides a 171-flag list into something scannable.
- fleet: not measured

### S-068: clap-style leading name/author/homepage banner

- id: S-068
- looks like: |
      zoxide 0.9.9
      Ajeet D'Souza <98ajeet@gmail.com>
      https://github.com/ajeetdsouza/zoxide

      A smarter cd command for your terminal
- tools: zoxide, cargo
- handling: Clap's own help template renders a name-and-version line, an author line and
  a homepage line as one leading paragraph before a blank line and the real
  description. Concatenating every leading column-zero line put the email
  address and URL into the shown description. The banner is recognized
  structurally, by an exact two-token name-version first line or a URL or
  email address anywhere in the paragraph, never by comparing against the
  tool's own name, and is only dropped when a later paragraph exists to fall
  back to.
- fleet: not measured

### S-069: verbatim example line kept on its own line inside a description

- id: S-069
- looks like: |
      Example: grep -i 'hello world' menu.h main.c
- tools: grep
- handling: The description is handed to the sanitizer with its line and paragraph
  structure intact rather than pre-flattened with spaces, since deciding which
  line break is a hard wrap and which is real structure belongs to the
  sanitizer, not the parser. Joining early would throw that evidence away
  first.
- fleet: not measured

### S-070: command-mode seeded from prose naming a VERSION-shaped placeholder

- id: S-070
- looks like: |
      These are common Git commands used in various situations:
        start a working area (see also: git help tutorial)
           clone      Clone a repository into a new directory
- tools: git, containerd, ctr, systemd-creds
- handling: Git's own command-group headings never say the word command, but the leading
  blurb introducing them does, so command mode is seeded only from that
  leading description, never from the usage synopsis line. Seeding from the
  synopsis was tried and reverted, because the ordinary docopt placeholder
  COMMAND there reached unrelated headings: containerd and ctr both write that
  placeholder and seeding from it alone turned their unrelated VERSION heading
  into a fabricated subcommand literally named their own version string.
- fleet: not measured

### S-071: Examples:/Report bugs region fenced off from real structure

- id: S-071
- looks like: |
      Examples:
        jar --update --file foo.jar --main-class com.foo.Main --module-version 1.0
            -C foo/ module-info.class
- tools: tar, bpftrace, jar
- handling: An Examples: or Report bugs heading is tracked as an ignorable region so its
  worked-example rows never become fake subcommands or flags. tar's own block
  contains lines starting with the bare word tar, which would otherwise look
  like a subcommand entry, and bpftrace's and jar's own example invocation
  lines are structurally indistinguishable from a genuine stanza head or flag
  row. A prose sentence can obscure the Examples: marker by sitting directly
  above it; the region reopens only on a dedent or an independently attested
  flag section at or below the marker's indent. The lines of a bare
  `Example`/`Examples` block at the document's left edge are kept verbatim as
  the node's examples: an indented block ends at the first shallower line, a
  flush block ends at the first flush line that is not a command invocation.
  An `Example usage:` heading at the left edge also heads examples when a
  synopsis already sits above it and every line of its block opens with the
  tool's own name (`jfr configure ...`); the block leaves the description.
  A text whose only usage is that block keeps it as usage (S-196).
- fleet: the root sweep of 2271 PATH tools changed none, 2026-11-02; the corpus holds 2 such blocks (`jfr`, `jfr configure`) and 1 text keeps it as usage (`brew`).

### S-072: free-running REPL banner explosion

- id: S-072
- looks like: |
      Available commands are:
         l            - List all installed modules
         q            - Quit the program
- tools: instmodsh
- handling: A Perl REPL that ignores --help free-runs printing its own banner until a
  wall-clock cap kills the probe. The captured output repeated almost exactly
  and parsed into 58,663 duplicate-named subcommands. A hard cap of 4096
  recovered entries per probe, plus deduplication by name, bounds both the
  entry count and the downstream merge cost.
- fleet: 58663 duplicate subcommands from one specimen before the cap, not dated

### S-073: argparse subparser choice-braced pseudo-entry

- id: S-073
- looks like: |
      positional arguments:
        {init,build,run}
          init            Initialize a new widget
          build           Build the widget
- tools: unnamed (argparse add_subparsers() convention generally, smokecli test
  fixture)
- handling: Argparse's own subparser blocks get first refusal on a positional-arguments
  heading, keyed on the stronger structural evidence of a choice-braced
  pseudo-entry with deeper lines beneath it. An earlier version gated on the
  heading text alone reading positional arguments, which collapsed a
  twelve-level command tree fixture to a single node; the text check was
  dropped entirely in favor of the structural one.
- fleet: not measured

### S-074: flag rows run directly into the usage line with no heading

- id: S-074
- looks like: |
         curl [options...] <url>
- tools: curl, pptpsetup, ssh-keygen
- handling: Curl indents its thirteen flag rows by one space directly under its usage
  line, with no blank separator and no Options heading. A usage continuation
  line is only ever an alternative invocation form and never opens with a
  dash, so a continuation line that reads as a flag entry ends the usage block
  instead of being absorbed into it. Exception: a line indented to exactly
  the column where the entry's first argument starts, the hanging indent of
  a wrapped synopsis (`pptpsetup --create <T> ...` over `--username <U>`),
  continues the entry.
- fleet: not measured

### S-075: heading indented underneath its own synopsis

- id: S-075
- looks like: |
      Usage: ar [emulation options] [-]{dmpqrstx}[abcCDfilMNoOPsSTuvV...] archive [member-file...]
       commands:
- tools: ar
- handling: Binutils ar indents its whole body, including a heading, under the synopsis
  line. Indentation alone reads every line after the first heading as a
  continuation, which used to join the heading and all eight command rows into
  one usage string and produce zero subcommands. A section heading always ends
  the usage block regardless of how far it is indented.
- fleet: not measured

### S-076: flush-left prose paragraph documents an option by name elsewhere

- id: S-076
- looks like: |
      options:
              --for-removal
        -l    --list

      The --for-removal option limits scanning or listing to APIs that are
      deprecated for removal.
- tools: jdeprscan, jdeps
- handling: The options table is a bare list of spellings with no description column,
  and every option's prose lives in its own flush-left paragraph further down
  the document. A qualifying paragraph must sit at a shallow indent with no
  line starting with a dash, and open with an article, one option spelling, an
  optional parenthesized alias list, then the word option, flag or switch. The
  backfill never creates a flag the table did not already list and never
  overwrites a description the table itself supplied.
- fleet: 8 flags moved from 0.0 percent with text to fully described

### S-077: negatable boolean flag with a bracketed no- prefix

- id: S-077
- looks like: |
        -S, --[no-]staged     restore the index
        --[no-]ignore-unmerged
                              ignore unmerged entries
- tools: git
- handling: GNU getopt_long's negatable-boolean convention writes a bracketed no- prefix
  inside the long option's own name. The long-option grammar required an
  alphanumeric immediately after the double dash, so a short-spelled negatable
  row silently lost its long name and a long-only negatable row was discarded
  entirely. The fix recovers the base name with a negatable flag set, and the
  long name never contains a bracket character afterward.
- fleet: not measured

### S-078: declared positional block under an argparse heading

- id: S-078
- looks like: |
      usage: uobjnew [-h] [-l {c,java,ruby,tcl}] [-v] pid [interval]

      positional arguments:
        pid                   process id to attach to
        interval              print every specified number of seconds
- tools: argparse-family tools (uobjnew)
- handling: Argparse's own positional arguments heading lists plain positional operands
  separately from the usage synopsis, which states only whether each is
  optional or repeatable. The block and the synopsis are merged rather than
  appended, so an operand named in both places gains a description without
  becoming two entries. This recognizer runs only once the subparser scan
  (S-073) has already declined.
- fleet: not measured

### S-079: self-similar subcommand probe result

- id: S-079
- looks like: |
      no verbatim excerpt in source
- tools: systemctl, llvm-ar, pnpm
- handling: Some tools permute --help to the front of their own argument processing
  regardless of what precedes it, so a probe comes back identical to help already
  returned for an ancestor command path. Reading that as the node's own children
  turns a harmless command list into an unbounded recursive re-probe. Whenever
  selected help repeats a strict path ancestor for the same resolved binary and
  current root generation, that node degrades to verbatim with an empty,
  known-complete child list instead of cascading further. Siblings, unrelated
  paths, other binaries and merely similar documents stay independent. The
  history keeps a hash and a length for each path, holds at most 4,096 documents,
  and records nothing once full, in which case the node parses normally.
- fleet: one live incident starved the UI thread for over 45 seconds on a 4-core
  machine; pnpm 11.22.0 repeats its `audit` help below the root, reproduced
  2026-09-03, not otherwise fleet-measured

### S-080: truncation confession (tool names its own missing content)

- id: S-080
- looks like: |
      This is not the full help, this menu is stripped into categories.
      Use "--help category" to get an overview of all categories.
      -h      -- print basic options
      -h long -- print more options
      --help={common|optimizers|params|target|warnings|...}
- tools: curl, ffmpeg, gcc
- handling: Some tools announce their own --help is partial and name the flag that gets
  the rest, in a quoted directive, an unquoted flag-table row, or a flag-value
  row opening a class enumeration. Each shape is matched on content only,
  never on tool name, and each recovered word is checked against a closed
  vocabulary before the parser probes it as a follow-up argv. curl's own all
  category is followed and recovers 258 flags against 12 from the plain
  --help; gcc's class word is recorded but deliberately not followed.
- fleet: curl --help recovers 12 flags, curl --help all recovers 258, not otherwise
  measured fleet-wide

### S-081: multi-byte glyph lands mid-character at a byte offset

- id: S-081
- looks like: |
      no verbatim excerpt in source
- tools: unnamed
- handling: A function that measures how much text a caller consumed does not assume two
  string parameters are related by simple truncation, and returns no separator
  found rather than panicking when a byte count lands off a character
  boundary. This exists because a box-drawing glyph in a real captured
  document once landed mid-character and shipped a crash; the fix degrades
  safely instead of trusting the call site.
- fleet: not measured, referenced as a shipped crash with no count given

### S-082: aligned second-spelling column read as description

- id: S-082
- looks like: |
       -A             --smarthome             Enable smart home key
        -l    --list
       -f progfile    --file=progfile
- tools: nano, jdeprscan, awk, gawk, nawk, ntfsmove, ntfswipe, less, strip, objcopy
- handling: A row's second column is itself another spelling of the same option, not the
  start of its description, but the ordinary description-gap finder cuts at
  the first wide gap and reads the long spelling as prose. jdeprscan's long
  spellings vanished from the tree entirely and every one of nano's 52 flags
  kept only its short spelling with the long one glued onto its description. A
  run qualifies only when exactly one of its leading cells is a long spelling,
  since a run of two shorts or two longs is a genuine two-column table of
  separate options.
  A block that already writes short and long spellings side by side on one
  space, three rows or more, also reads a row with a wider gap between the two
  as the same pair (`-M  --merge-notes`, `corpus/aarch64-linux-gnu-strip/2.42`).
- fleet: 24 adjacent cell pairs across 5 tools, 2301 frozen captures, 2026-08-22;
  the one-space pair layout moved strip and
  objcopy (4 binaries) of 2271 swept PATH tools, 2026-11-02.

### S-083: alias run keeps every recognized spelling, not just the first pair

- id: S-083
- looks like: |
      --replace -R chain rulenum
      -? -h --help
      --quiet --noquiet --verbose --noverbose
- tools: iptables, jdeprscan, dpkg-split, gold, screen, xxd, socat-mux.sh, pod2html, javac, javadoc, pod2text, ld, add-apt-repository, asan_symbolize
- handling: The parser keeps every recognized spelling in one run rather than only the
  first short and first long spelling found. A run may continue on bare
  whitespace only while the previous spelling was a genuine short flag; a
  further long-like spelling needs an explicit comma or pipe separator. A row
  that repeats its value placeholder after every spelling records the value
  once, on the first sighting, so the alias list can resume after it. Leftover
  text is never read as the next flag's own name serving as this flag's value.
  A single-dash word after an alias separator is a spelling in its own right
  when the value before it was spaced or `=`-joined (`-h FILENAME, -soname
  FILENAME`, `--width=N, -width`); after a glued value (`-dsa |
  -disablesystemassertions`) it is not. A value followed by its own bracketed
  repeat, `SOURCESLIST [SOURCESLIST ...]`, keeps the repeat in the value name as
  the tool wrote it (`corpus/add-apt-repository/0.99.49.4`); no field says "one
  or more" for a flag's value.
- fleet: comma-joined single-dash aliases moved 11 of 2271 swept PATH tools (ld
  and gold in 8 binaries, javac,
  javadoc, pod2text); the repeated placeholder moved 4 (add-apt-repository,
  apt-add-repository, asan_symbolize, asan_symbolize-18), 2026-11-02.

### S-084: delimited flag alternation inside an option-table row

- id: S-084
- looks like: |
      {-i|--input} <input xml file>
      {-v | --version}
- tools: cache_restore, eqn, xfs_io, era_invalidate, era_dump, cache_dump, cache_metadata_size, thin_dump
- handling: A brace or bracket delimited group whose every member is a bare flag
  spelling is read as an alternation of flag spellings and rewritten into the
  ordinary comma-free alias list the rest of the grammar reads. Before this
  rule cache_restore lost all eight of its flags because a leading brace was
  never recognized as starting a flag entry, eqn read --version as carrying a
  literal closing-brace value, and xfs_io's row was never recognized as
  starting with a dash at all. A member carrying its own value inside the
  alternation is refused rather than guessed, since attributing the value to
  the right alternative is genuinely ambiguous.
  A whole row wrapped in one brace group around a single spelling and its value,
  `{-o <xml file>}`, is read as that spelling and value, and starts a flag row
  (`corpus/era_invalidate/0.9.0`).
- fleet: brace-wrapped rows with a value appear in 5 of 2271 swept PATH tools
  (era_invalidate, era_dump, cache_dump,
  cache_metadata_size, thin_dump), +8 flags, 2026-11-02.

### S-085: duplicate spelling refused within one alias list

- id: S-085
- looks like: |
      -c, --check, --check=diagnose-first
      -? -h --help -help
- tools: sort, jdb
- handling: A spelling identical to one already collected in the same run is never
  recorded a second time. GNU sort restates the same name a second time as a
  value-bearing form, and jdb's own multi-letter single-dash spelling
  currently truncates to its first character and can collide with an
  already-collected short spelling. The guard leaves the rest of the fragment
  unconsumed rather than recording a repeated name.
- fleet: measured at zero legitimate occurrences fleet-wide before this grammar
  existed, not otherwise dated

### S-086: plus-or-minus flag notation (`+|-x`, `+x|-x`)

- id: S-086
- looks like: |
      +|-e s  exempt s *RISKY*
- tools: lsof
- handling: Fixed. A `+|-x` or `+x|-x` token (`layout.rs::plus_minus_pair_rest`) opens a
  flag row on its own, no neighbor evidence needed, and is one entity
  carrying both spellings, `+x` then `-x`, with its value and the row's
  own description verbatim (`flag_rows.rs::parse_plus_minus_pair_spec`).
  `+f|-f  +filesystem or -file names` keeps its per-polarity text and
  `+|-f[gG] flaGs` is a second entity with the same spellings, both rows'
  text kept. A glued `[gG]` is the optional value; a nested bracket value
  (`[t[m<fmt>]]`) is read whole, and text the column splitter leaves after
  the value joins the description. The ordinary alias grammar still does
  not read a bare plus as an alias left side
  (`separator_has_a_left_operand`); the row is recognised before it.
- fleet: same sweep as S-036, 2026-10-03: lsof gains `+c`, `+d`, `+D`,
  `+E`, `+m` and the `+x` spelling of `-e -f -L -M -r -w`; 0 flags lost

### S-087: GNU getopt bundled cluster below the collapse floor, and above it

- id: S-087
- looks like: |
      [-2CDlNuVv]
      [-AbdDefhHIJKlLnNOpqStuUvxX#]
- tools: tmux, groff, tcpdump, od, pod2text, showmount, e2image, whereis,
  tree, e2fsck, tic, mkfs.ext4, badblocks, zipinfo, fc-validate, psfxtable,
  setfont, sg_map, umount.nfs, blkmapd, debconf-set-selections, dhcpcd,
  dumpe2fs, filefrag, grops, logsave, rpcbind, sm-notify, ssh, strace,
  vm-support, wpa_supplicant, xfs_copy, xfs_io
- handling: A usage synopsis token like this names a set of bundled boolean switches,
  not one flag with a long glued-on value, but the ordinary flag grammar alone
  cannot tell the two apart. A synopsis-only check splits the cluster into one
  boolean flag per member when it has at least three members, all distinct
  characters, and either the letters read in alphabetical order or the
  swallowed half mixes upper and lower case. The identical glued shape in an
  option-table row is never split, since that is a genuinely correct
  single-dash value convention such as gcc's -Wall. See S-034 for the
  deliberately unsplit two-character case below this floor.
- fleet: 58 tools and 465 destroyed flags on a full-PATH sweep of 2302 tools, average
  8 lost flags per affected tool, 22 at the worst, not dated

### S-088: parenthesized alternation group spanning many physical lines (LVM)

- id: S-088
- looks like: |
      vgchange
      ( -l|--logicalvolume Number,
        -p|--maxphysicalvolumes Number,
        -u|--uuid,
             --setautoactivation y|n )
- tools: vgchange, lvconvert, vgck
- handling: LVM's own convention states that for options listed in parentheses, any one
  of them is required. A bare open parenthesis immediately followed by a flag
  token opens the group, tracked by running paren depth across physical lines,
  including across a blank line, rather than per-line content, closing on the
  row carrying the matching close paren. Each member row's own leading dash,
  comma and closing parenthesis are stripped before the remainder is handed to
  the ordinary flag-spec grammar.
- fleet: not measured

### S-089: stanza head names exactly one mode-selecting flag

- id: S-089
- looks like: |
      Activate or deactivate LVs.
      vgchange -a|--activate y|n|ay
        [ -K|--ignoreactivationskip ]
- tools: vgchange, blkid, jar
- handling: A synopsis head line that repeats the tool's own name followed by exactly
  one flag spelling, naming no second flag anywhere else on the line,
  documents that mode's own selecting flag. Refused when a second flag appears
  anywhere in the line, since blkid glues a second flag inside a bracket group
  and jar's example line chains several real flags with no brackets, either of
  which would otherwise fabricate one merged flag or drop a real one.
- fleet: not measured

### S-090: table border decoration between a heading and its rows

- id: S-090
- looks like: |
      ------  -----------
- tools: jmod, apparmor_parser
- handling: A token made of nothing but three or more dashes sitting directly under a
  two-column heading is table border decoration, refused as a flag row so it
  cannot fabricate a flag literally named with dashes. A run of exactly two
  dashes stays eligible, since a bare double-dash end-of-options marker is a
  real, meaningful row in some conventions.
- fleet: not measured

### S-091: help text split across stdout and stderr, judged by shape

- id: S-091
- looks like: |
      cmp_main:...:CMP info: using section(s) 'cmp' of OpenSSL configuration file ...
      Usage: cmp [options]
      Valid options are:
- tools: openssl (roughly 150 subcommands in this shape, cmp among them), mkfs.fat,
  tune2fs, btrfs-convert, xfs_scrub, encguess, ntfssecaudit, bzless, bzmore
- handling: Some tools print diagnostic banner lines to one stream and their entire real
  help document to the other, so testing only whether a stream is non-empty
  picks the wrong one. Each stream is judged on its own structural
  plausibility, preferring the one that actually looks like help output when
  the two disagree, defaulting to stdout on every other combination including
  a tie, except that a stdout of one non-blank line (`bzless`'s
  `------> --help <------`) yields to a stderr that parses to any entries.
  The raw verbatim pane keeps both streams separate and labelled rather
  than merging them.
- fleet: 200 of 656 fleet-wide fabrications attributed to a second copy of this rule
  drifting out of sync, not dated

### S-092: flush-left settings table misread as subcommands

- id: S-092
- looks like: |
      Variables (--variable-name=value)
      and boolean options {FALSE|TRUE}      Value (after reading options)
      commit                                0
      init-command                          (No default value)
- tools: mysqlslap, dnf
- handling: At a shared flush-left indent nothing structurally separates a heading from
  an ordinary data row, so every row becomes a candidate heading for the rows
  beneath it, and a row like init-command satisfies a naive commands-word
  test. A dedicated check now requires the heading to be a genuinely
  recognized command heading and every row to be column-aligned, keeping a
  flush-left table of settings from ever being promoted to subcommands. A row
  that is itself column-aligned like a table row is also refused as a
  candidate heading.
- fleet: 28 fabricated subcommands from one specimen before the fix, not dated

### S-093: flat comma-separated applet list (busybox)

- id: S-093
- looks like: |
      Currently defined functions:
          [, [[, acpid, add-shell, addgroup, adduser, adjtimex, ar, arch, arp,
          arping, ash, awk, base32, base64, basename, bc, bunzip2, bzcat, ...
- tools: busybox
- handling: Busybox lists every applet as one flat, tab-indented, comma-separated run
  with no per-entry description and no column gap anywhere, a shape the
  ordinary one-entry-per-line bare-block scan cannot express. A dedicated scan
  is gated on a profile flag rather than loosening the shared engine's general
  grid rule for every framework, and on the heading already being recognized
  or continuing a command-mode chain, since the heading text itself, currently
  defined functions, does not contain the word command.
- fleet: recovers over 250 real applets on this machine's busybox, not dated

### S-094: non-command "help topics" heading breaks a sticky command chain

- id: S-094
- looks like: |
      no verbatim excerpt in source
- tools: gh
- handling: Cobra applications commonly add a help topics section listing names, such as
  environment or reference, that are documentation topics rather than
  invokable subcommands. Because this section sits at the same indent as, and
  right after, several real command groups, the engine's own same-indent
  sticky chain rule would otherwise carry command mode straight through it. A
  framework-specific non-command heading marker stops the section itself from
  being read as commands and breaks the sticky chain for anything that
  follows.
- fleet: not measured

### S-095: plus-prefixed option row

- id: S-095
- looks like: |
      +			Start at end of file
      +<lnum>		Start at line <lnum>
- tools: vim.basic, vim, vi, view, rvim, rview, ex, nvim, vim.tiny, vimdiff, pr
- handling: Fixed. `scan_flags_block` (`mandible-extract/src/help_text/sections/flag_rows.rs`)
  admits a `+`/`+<placeholder>` row as an entry only beside a flag-shaped
  neighbor row (`has_flag_shaped_plus_neighbor`, the same evidence the
  detector's own `has_flag_shaped_neighbor` requires), never through
  `is_flag_shaped`/`looks_like_flag_start`, which stay deaf to a bare `+`
  everywhere else. The row's spec text is read by a dedicated
  `parse_plus_sigil_spec`, reachable only from that gated path, never
  through the ordinary `parse_flag_spec`/`try_bare_sigil` grammar a prior,
  reverted attempt widened unconditionally and fabricated flags on
  `git-lfs` (an AsciiDoc list-continuation marker) and `date` (a
  `%`-conversion-modifier table row) with. Distinct from S-086, the
  plus-or-minus alternation. A `+` row that joins `, --long` to an ALL-CAPS
  placeholder (`+FIRST_PAGE[:LAST_PAGE], --pages=...`) needs no neighbor
  (`plus_row_names_long_alias`), and may open a headingless block
  (`corpus/pr/9.4`).
- fleet: sweep-diff against unmodified `origin/main`: 20 flag(s) gained
  across 10 tool(s), 0 lost, 2026-09-04. Every gain checked against the
  tool's own `--help` text. `git-lfs` and `date` unchanged (0 flags each,
  before and after).

### S-096: end-of-options marker row dropped

- id: S-096
- looks like: |
      --			Only file names after this
- tools: vim.basic, nvim, lldb-server, lldb-server-18, lsof, tree, awk, gawk, nawk, getopt
- handling: Fixed. `parse_flag_spec`'s `try_bare_sigil` reads a
  bare `--` fragment as spelling `--` (`Dashes::None`, so it renders
  verbatim). Only a real terminator (nothing left, or whitespace/an alias
  separator — `cargo fmt`'s synopsis fragment `-- <rustfmt_options>...`)
  may follow the marker; glued onto more name-shaped text (`objdump`'s
  `--[section-]headers` optional-bracket-prefix convention) it is left
  alone, so the marker is never fabricated out of an unrelated long name's
  own unread tail. Revised: the value that follows the marker used to
  truncate at its first space, dropping every later word — `lldb-server
  gdbserver`'s `-- program args` kept `program` and silently lost `args`
  (AGENTS.md §3.9). A row whose only spelling so far is the bare marker,
  followed by a bare word run (never an already-structured `<value>`/
  `[value]` spec `try_value` already reads correctly), now takes the
  whole remaining row as one value; `cargo fmt`'s own angle-bracket case
  is untouched. Open: a usage line that brackets the marker before an
  operand, `lldb-server gdbserver`'s `[[--] program args...]`, documents
  an optional `--` separator followed by a positional, and its `-- program
  args` row is that same separator. The tree still reads a flag `--` with
  value `program args` and no `program` positional. The open case is the
  `[xfail]` fixture `corpus/lldb-server/18.1.3-dashdash`, which asserts
  `must_contain_positionals_by_path` for `gdbserver`. Fixed: see
  S-153, whose `[[--] word...]` group reading recovers `program` (optional)
  and `args` (optional, repeatable), and a `-- word word` flag row that
  restates those operands is dropped as a flag and describes `program`.
  `corpus/lldb-server/18.1.3-dashdash` is promoted.
  The usage-synopsis dedupe (`flag_spelling_already_present`) matches a
  dashless spelling by name, so the synopsis `[--]` merges into the
  described table row instead of staying a second, undescribed `--`
  (`corpus/lsof/4.95.0-end-of-options`); awk's `--` repeated across two
  synopsis forms folds the same way.
- fleet: `end-of-options-marker` (`xtask/src/end_of_options_marker.rs`) fell
  from 26 tool(s)/26 finding(s) to 0/0 in a full-PATH sweep, 2026-09-03
  (`step3-sweepdiff-plus-prefixed-option.txt`): 0 losses. Ratchet-gated at
  zero (`coverage --check`, `xtask/src/main.rs`'s `eom_ratchet` block):
  gate holds, self-checks conclusive.

### S-097: glued optional value spec loses everything after the first bracket

- id: S-097
- looks like: |
      -V[N][fname]		Be verbose [level N] [log messages to fname]
- tools: vim.basic, nvim, vim, vi, view, rvim, rview, vim.tiny, vimdiff, ex
- handling: Fixed. `try_value` in `mandible-extract/src/help_text/grammar.rs` folds every
  bracketed group glued directly onto the first into one value name,
  because `Entity::value_name` is a single field. The fold keeps the
  source spelling of the whole glued run, brackets included: `-V[N][fname]`
  becomes the value `[N][fname]`, not `N fname`, since each group is
  independently optional. A group is folded only when it carries a letter
  or a digit and no unclosed bracket, so `xxd`'s `-s [+][-]seek` and
  `fzf-tmux`'s `-p [WIDTH[%][,HEIGHT[%]]]` are left exactly as they were
  rather than gaining a value name made of punctuation; `gold`'s `--debug
  [all,files,script,task][,...]` folds nothing either, since the second
  group is punctuation-only. `entity_value_text`
  (`mandible-tui/src/render/detail_pane/entity.rs`), the flag table's own
  renderer, wraps an `Optional` value name in a bracket; it skips that
  wrap when the name already starts and ends with a bracket, so a folded
  run is never double-bracketed. `Entity::spelling` in
  `mandible-core/src/entity.rs` also wraps an `Optional` value name, in
  `[=VALUE]`, unconditionally; it is unaffected here, since one added
  bracket layer around an already-bracketed run is not a doubled bracket
  the way a bare re-wrap would be.
- fleet: `second-optional-value-dropped`
  (`xtask/src/second_optional_value_dropped.rs`) fell from 13 tool(s)/13
  finding(s) to 3/3 in a full-PATH sweep of 2264 tools, 2026-09-03. The
  same sweep-diff shows zero losses and zero flag gains, with a repaired
  value name on 10 tools. The three that remain carry the shape behind a
  bracket the fold refuses, so this is not ratchet-gated at zero. The
  value name's spelling changed from space-joined to bracket-preserved on
  2026-09-04: a full-PATH sweep of 2264 tools shows 0 flag-count losses,
  0 flag-count gains, and the `value_name` field changed on the same 10
  tools (ex, nvim, rview, rvim, vi, view, vim, vim.basic, vim.tiny,
  vimdiff), each checked against its own raw `--help` text.

### S-098: parenthetical qualifier read as a value and truncated

- id: S-098
- looks like: |
      -r			List swap files and exit
      -r (with file name)	Recover crashed session
- tools: vim.basic, aa-status, dpkg-buildflags, grub-mkimage, javadoc, rsync
- handling: Fixed. `mandible-extract/src/help_text/sections/emit.rs`'s
  `repair_parenthetical_value` fires only on the defect's own signature, a
  value name that starts with `(`. A one-word parenthetical is a value
  placeholder and keeps naming the value without its parens
  (`dpkg-buildflags --export (sh|make|cmdline|configure)`). A parenthetical
  opening with the connector `with` names its value in the words after it
  (`-r (with file name)` gives `file name`). Any other phrase is prose, so
  the value is dropped and the whole `(...)` text moves to the front of the
  description rather than being cut at the first space.
- fleet: `parenthetical-qualifier-as-value`
  (`xtask/src/parenthetical_qualifier_as_value.rs`) fell from 9 tool(s)/9
  finding(s) to 0/0 in a full-PATH sweep of 2264 tools, 2026-09-03.
  Ratchet-gated at zero by `coverage --check`. The same sweep-diff shows
  zero losses and zero flag gains, with a repaired value name on 17 tools.

### S-099: alias pair joined by the word "or"

- id: S-099
- looks like: |
      -h  or  --help	Print Help (this message) and exit
      -h or -? or --help    print this message and exit
- tools: vim.basic, nvim, icupkg, genrb, pkgdata, sg_map, getpcaps, mariadb-find-rows
- handling: Fixed. `strip_or_alias_separator` in
  `mandible-extract/src/help_text/grammar.rs` reads the bare word `or` as an
  alias separator beside `,` and `|`, and `extend_gap_past_or_joined_alias`
  in `sections/entry.rs` pushes the description-column boundary past the
  second spelling so it is not read as description. Both demand positive
  evidence: the word after `or` must be a whole spelling, and it must end
  the spec fragment, meet a real column boundary, or be followed by another
  `or` in a chain. `pod2man`'s sentence `--lquote or --rquote overrides
  --quotes.` and `java`'s `-m or --module <module>/<mainclass> are passed`
  continue after one space, so neither becomes an alias row. The
  value-carrying form, both spellings repeating the value word
  (`icupkg`'s `-s path or --sourcedir path`), is handled by
  `or_alias_continues` in the same file: it demands a value on the second
  spelling too, and that value must clear the same ends-the-spec gate. The
  first spelling's own value word names the joined entity when the two
  differ, the same first-value-wins rule alias lists already use for `,`.
  `icupkg`'s `-c or --copyright include the ICU copyright notice` is a
  still-open case of the value-free form: `--copyright` is followed by its
  description across one space rather than a real column boundary, so the
  gate refuses it and `-c` keeps the fabricated value `or`.
- fleet: `or-joined-alias` (`xtask/src/or_joined_alias.rs`) fell from 30
  tool(s)/134 finding(s) to 9/15 in a full-PATH sweep of 2264 tools,
  2026-09-03. The same sweep-diff shows a repaired alias list on 26 tools
  and one flag-count loss, `icupkg` 21 to 20, where a duplicate `--help`
  carrying no description and no value was absorbed into the `-h, -?,
  --help` group that carries both. The value-carrying continuation moved
  one tool, `icupkg`, in a full-PATH sweep of 2264 tools, 2026-09-04: nine
  rows (`-C`/`--comment`, `-a`/`--add`, `-d`/`--destdir`, `-m`/`--matchmode`,
  `-o`/`--outlist`, `-r`/`--remove`, `-s`/`--sourcedir`, `-t`/`--type`,
  `-x`/`--extract`) gained their second spelling with zero flag-count
  losses fleet-wide; no other `PATH` tool on this sweep carries the
  shape, so this increment does not clear the five-tool bar on its own.

### S-100: usage alternative reaches the tree without its own description

- id: S-100
- looks like: |
         or: vim [arguments] -t tag          edit file where tag is defined
         or: vim [arguments] -q [errorfile]  edit file with first error
- tools: vim.basic, nvim, dhcpcd, gettext, rpcinfo, ntfssecaudit, ar
- handling: Half fixed. `extract_usage_flags` in
  `mandible-extract/src/help_text/sections/usage.rs` attaches a following
  single-member bracket group to a bare flag token, so `-q [errorfile]`
  reaches the tree with the optional value `errorfile`. The group must name
  something, meaning it carries a letter or a digit, which leaves
  `lvextend`'s `-L|--size [+]Size[m|UNIT]` alone, and the end-of-options
  marker never takes a value, which leaves `fsck`'s
  `-- [fs-options]` alone, and the option-list word written `[<options>]`
  after a bare flag is never its value (`git diff --no-index [<options>]
  <path> <path>`). The missing-description half of this shape is
  still open: a synopsis line that describes its own alternative gives the
  flag no description.
- fleet: `usage-only-value-name` (`xtask/src/usage_only_value_name.rs`)
  fell from 76 tool(s)/255 finding(s) to 66/244 in a full-PATH sweep of
  2264 tools measuring this change alone, 2026-09-03. That sweep-diff shows
  zero losses and zero flag gains, with a recovered value name on 19 tools.
  The count reads 75/311 with the S-099 alias join also applied, because a
  joined alias row reaches the synopsis as one flag and surfaces more rows
  of this shape than it repairs.

### S-101: repetition dots glued to an operand name

- id: S-101
- looks like: |
      Usage: aarch64-linux-gnu-dwp [options] [file...]
      usage: bc [options] [file ...]
- tools: aarch64-linux-gnu-dwp, dwp, demandoc, lsattr, lsinitramfs
- handling: A shared predicate marks an operand repeatable when it ends in two or
  more dots after trimming a trailing `]` or `)`. It backs both the main
  positional loop and the tail-operand recovery path. The operand reaches the
  tree named `file` and repeatable, matching `corpus/aarch64-linux-gnu-dwp/2.42`.
- fleet: 11 tools gained the marker in a direct before/after diff over captured bytes,
  2026-09-03. Zero tools changed any other way and zero of 38 checked controls moved.

### S-102: one spelling documented on two rows, folded before display

- id: S-102
- looks like: |
      -r			List swap files and exit
      -r (with file name)	Recover crashed session
- tools: vim.basic, ffplay, ffmpeg, curl, gcc, as, dpkg, tar, du, expand, lsof,
  update-xmlcatalog, rust-lldb, qemu-arm64-static, ptargrep, pod2man,
  mkfs.bfs, man-recode, icupkg
- handling: A tool may document one spelling on two rows for two forms, and the parser
  extracts both. The interactive display then folds them into one entity,
  keyed on spelling alone, and picks the value name and the description from
  different members. One row's description reaches no rendered surface. The
  extraction is correct and the loss happens after it.
  The `same-spelling-fold-loss` fix addresses the merge half, for vim.basic's
  own instance: `+` ("Start at end of file") and `+<lnum>` ("Start at line
  <lnum>") shared one identity key and disagreed about taking a value, so
  `mandible_core::merge::merge_entity_lists` picked one row's description
  and attached the other row's value to it. `split_disagreeing_rows`
  (`mandible-core/src/merge.rs`) now refuses to fold two entities that
  share an identical source set and disagree about taking a value or about
  their own description, so the two rows survive as two entities instead
  of one that mixes them. Chosen over inventing a two-description IR field,
  which would concatenate two sentences the tool never wrote as one.
  Cross-source disagreement (one tier saw a value, another did not) still
  merges as before — the refusal is scoped to entities sharing one source.
  This half is invisible to `xtask corpus`/`coverage`: both extract through
  a single-candidate path that short-circuits before the merge fold ever
  runs, so only the TUI (`Runner::fill_node`, which always adds `existing`
  as a second candidate) exercises it. Verified instead by unit tests in
  `mandible-core/src/merge.rs`
  (`same_source_rows_that_disagree_about_taking_a_value_stay_two_entities`)
  and a pty screen of `./target/release/mandible vim.basic`, which shows
  `+` with "Start at end of file" and `+<lnum>` with "Start at line
  <lnum>" as two rows. The remaining tools on this entry's list are `ffplay`, `gcc`,
  `curl`, etc. — their same-spelling pairs are still open, since this fix
  addresses the value-disagreement/description-disagreement shape
  generally but was verified against vim.basic specifically.
  icupkg's own instance of this identity collision (`-tl`/`-tb`/`-te`, one
  option's three literal choice values written once per row) sits one
  layer earlier, in extraction itself, and needs a different fix (folding
  the three rows into one entity's `choices`). A prototype was built and
  moved only `icupkg` in a full-`PATH` sweep, below the five-tool bar, so
  it was not shipped. The merge half already restores the three rows'
  own descriptions; what stays open is folding them into one option's
  `choices`, which `corpus/icupkg/74.2` asserts.
- fleet: 18 of 133 corpus fixtures carry a spelling on two entities with
  different descriptions, 2026-09-03. Measured loss between the extracted
  count and the rendered count: ffplay 1136 to 465, gcc 43 to 37, curl 258
  to 253, as 61 to 59, vim.basic 45 to 43, tar 159 to 157, du 29 to 28,
  expand 5 to 4. The merge-time fix is invisible to this instrument (see
  above), so the merge fix leaves this count where it was. `same-spelling-fold-loss`
  (`xtask/src/detector/same_spelling_fold_loss.rs`), wired into `xtask
  coverage`'s aggregate, reads **182 tools / 664 findings** in a full-`PATH`
  sweep of 2319 tools — clearing the five-tool bar by a wide margin, a
  stronger argument for shipping the merge half than the information-loss
  rule alone. Not calibratable against the seed-2/4/5/6 audit (no labelled
  member); not gated (the merge half it argues for is invisible to this
  same sweep, so a gate here would ratchet a number the fix cannot move).

### S-103: a command's wrapped description invents a subcommand

- id: S-103
- looks like: |
        ls, list                 Print all the versions of packages that are
                                 installed, as well as their dependencies, in a
                                 tree-structure
- tools: pnpm
- handling: A command's description wraps onto a physical line with no column of
  its own. The generic layout parser's heading fallback misreads an earlier
  ragged-indent row as a section heading (see S-104), and the orphaned
  continuation's own leading word then reads as a fresh subcommand.
  `scan_ragged_command_run` recognizes the owning row directly, before the
  heading fallback ever sees it, so the continuation folds into that row's
  description instead of becoming a node. Fixed. The fix moves 2 tools
  fleet-wide, below the five-tool bar in AGENTS.md §3.1; shipped as a
  recorded exception (docs/design.md §16).
- fleet: 0 after the fix (pnpm's 2 inventions, `tree-structure` and `package`,
  both gone), 2026-09-03. The `wrapped-command-continuation-as-subcommand`
  detector's own fleet-wide count is reported, not gated: a full sweep found
  1 unrelated tool it also fires on, not yet excluded by a declared scope.

### S-104: a short-alias prefix ragged-indents a command table's rows

- id: S-104
- looks like: |
        add                  Installs a package and any packages that it depends
     i, install              Install all dependencies for a project
    ln, link                 Connect the local project to another one
- tools: pnpm
- handling: A command table's rows carry an optional short-alias-comma prefix
  (`i, install`), which sits at a shallower indent than the unaliased rows
  around it. The generic layout parser's block scanners key a row-vs-
  continuation decision on one fixed indent baseline per block, which cannot
  admit both indents at once: the shallower row never opens a block and is
  dropped, and the deeper siblings after it get swallowed by the heading
  fallback (see S-103). `scan_ragged_command_row`/`scan_ragged_command_run`
  recognize each row directly, one physical line at a time, gated on the
  document already being in a command-listing context and on a run of 2+
  such rows in strict adjacency. Fixed. The fix moves 2 tools fleet-wide,
  below the five-tool bar in AGENTS.md §3.1; shipped as a recorded exception
  (docs/design.md §16).
- fleet: 0 after the fix (pnpm's 12 aliased-and-sibling rows all recovered:
  `i, install`, `ln, link`, `rm, remove`, `unlink`, `up, update`, `ls, list`,
  `outdated`, `why`, `c, config`, `init`, `publish`, `stage`), 2026-09-03. The
  `ragged-command-table` detector's own fleet-wide count is reported, not
  gated: a full sweep found it also fires on 144 tools whose "missing
  command" is really an unrelated bullet or reference list, not this shape.

### S-105: one-space description column on a pipe-joined alias row

- id: S-105
- looks like: |
      -? | -h | --help | -help to print this help message
- tools: jinfo
- handling: A row that joins several spellings with ` | ` documents its description
  after only one space, not the two-space or tab gap the layout splitter's
  column boundary requires. No entity in the group ever carries the
  description; the leading word of what should be the description
  (`to`) is instead read off the same line as a value name. Open defect,
  recorded by `corpus/jinfo/17.0.20`. `xtask detector`'s
  `single-space-description-column`
  (`xtask/src/single_space_description_column.rs`) generalizes this shape
  fleet-wide.
- fleet: `single-space-description-column` fires on 9
  tool(s) (27 finding(s)) in a full-PATH sweep,
  2026-09-03. Not calibrated: no labelled member exists in the audit
  manifest yet (spec §13.1e rule 2). Zero false alarms against every
  seed-2/seed-4 judged-`correct` tool; an earlier version misfired on
  `ip`'s packed alternation synopsis (a judged defect of a different
  family, not a blocking false alarm, but a real detector bug) and was
  narrowed before this count.

### S-106: long option name split at an underscore

- id: S-106
- looks like: |
      --auto_toc_prefix            automatic ToC entries prefix
      -e, --extended_fields
- tools: icupkg, sg_luns, compactsnoop-bpfcc
- handling: Open defect. The raw text documents one long spelling containing `_`, and the
  grammar reads the prefix before the underscore as the flag name and the rest
  as a value: `--auto_toc_prefix` becomes `--auto` valued `_toc_prefix`,
  `--extended_fields` becomes `--extended` valued `_fields`. `xtask
  detector`'s `underscore-in-long-option`
  (`xtask/src/detector/underscore_in_long_option.rs`) generalizes this shape
  fleet-wide.
- fleet: 38 tools, 58 findings, 2026-09-04

### S-107: usage continuation's own "or:" marker left in the form

- id: S-107
- looks like: |
      Usage: vim [arguments] [file ..]       edit specified file(s)
         or: vim [arguments] -               read text from stdin
- tools: vim.basic, nvim, cp, du
- handling: Open defect. A tool lines up alternative usage forms behind a repeated `or:`
  marker instead of `Usage:`. The marker is never stripped, so it reaches
  `CommandNode::usage` as if it were part of the synopsis. `xtask
  detector`'s `usage-alternative-or-prefix`
  (`xtask/src/detector/usage_alternative_or_prefix.rs`) generalizes this shape
  fleet-wide.
- fleet: 55 tools, 94 findings, 2026-09-04

### S-108: usage form's leading word spells the tool differently

- id: S-108
- looks like: |
      Usage: /usr/bin/cp [OPTION]... [-T] SOURCE DEST
      Usage: vim [arguments] [file ..]       edit specified file(s)
- tools: cp, du, ar, aarch64-linux-gnu-ar, vim.basic
- handling: A usage form's own leading word is the tool under a different spelling, either
  the resolved absolute path (`/usr/bin/cp` against node `cp`) or the
  dotted stem (`vim` against node `vim.basic`). The parser's
  entry-splitting site now resolves that word through
  `starts_with_tool_name_spelled_differently`, so a second usage line
  spelled as a path opens its own entry instead of joining the first, and
  operand recovery scoped to one primary line reaches it. The detail pane
  replaces the word with the node's own name instead of prefixing the name
  in front of it. `xtask detector`'s `usage-program-word-mismatch`
  (`xtask/src/detector/usage_program_word_mismatch.rs`) generalizes the
  shape fleet-wide, reimplementing the renderer's leading-run rule rather
  than importing it.
- fleet: 447 tools, 526 findings, 2026-09-04

### S-109: usage line ends in a run of several operands

- id: S-109
- looks like: |
      Usage: /usr/bin/ar [emulation options] [-]{dmpqrstx}[abcDfilMNoOPsSTuvV]
             [--plugin <name>] [member-name] [count] archive-file file...
- tools: ar, aarch64-linux-gnu-ar, applydeltarpm, claude, filefrag,
  gdk-pixbuf-pixdata, logsave, nft, unmkinitramfs, xdriinfo, xfs_mkfile
- handling: The usage line's own trailing run of two or more operands, bracketed or
  bare, now reaches the tree in source order, each operand keeping its own
  optionality and its own repetition marker. Distinct from
  `unparsed-tail-operand` (S-041), which covers a single trailing operand
  only. The run is read only behind an earlier bracket-delimited flag
  group, so a bare line whose first token takes its own value is refused
  rather than mined. `xtask detector`'s `multi-operand-usage-tail`
  (`xtask/src/detector/multi_operand_usage_tail.rs`) generalizes the shape
  fleet-wide.
- fleet: detector fires on 50 tools, 126 findings, over a 2318-tool sweep,
  2026-09-04. The fix moved 12 tools with zero losses on the same sweep.
  S-153's `[options] command` guard narrowing moves some of this
  detector's own remaining findings too (24 of the 30-tool family it
  resolved on a `--tools`-pinned sweep were part of the ambiguous
  remainder this detector counts); the updated full-`PATH` number has not
  been measured, so is not restated here.

### S-110: "or"-joined alias where both spellings carry a value

- id: S-110
- looks like: |
      -s path or --sourcedir path  directory for the --add items
      -c or --copyright include the ICU copyright notice
- tools: icupkg
- handling: Open defect. `or-joined-alias` (S-099) handles the value-free form only: its
  own row parser requires the bare word `or` as the second token, which a
  value word between the short flag and `or` shifts past. `-s`'s row keeps
  the short spelling with its own value and drops `--sourcedir` entirely;
  `-c`'s row (no value on either side) instead corrupts the short
  spelling's own value to the literal word `or`. `xtask detector`'s
  `or-joined-alias-with-values`
  (`xtask/src/detector/or_joined_alias_with_values.rs`) generalizes this shape
  fleet-wide.
- fleet: 5 tools, 13 findings, 2026-09-04

### S-111: glued optional groups reformatted, not kept as the source spelling

- id: S-111
- looks like: |
      -V[N][fname]		Be verbose [level N] [log messages to fname]
      -V[N][file]           Verbose [level][file]
- tools: vim.basic, nvim
- handling: Open defect. A flag's value spec is two or more glued optional groups,
  `[N][fname]`. `second-optional-value-dropped` (S-097) recovers both
  values, but folds them into one space-joined name, `N fname`, rather
  than keeping the source's own bracket spelling. `xtask detector`'s
  `glued-optional-group-spelling`
  (`xtask/src/detector/glued_optional_group_spelling.rs`) generalizes this shape
  fleet-wide.
- fleet: 10 tools, 10 findings, 2026-09-04

### S-112: bare `or` line read as an ordinary continuation

- id: S-112
- looks like: |
      Usage: sg_luns    [--decode] [--help] ... DEVICE
           or
             sg_luns    --test=ALUN [--decode] [--hex] [--lu_cong] [--verbose]
- tools: update-catalog, aria_read_log, mariadb-tzinfo-to-sql,
  mysql_tzinfo_to_sql, sg_luns, sg_test_rwbuf
- handling: Fixed. A usage line whose only content is the word `or` (any case,
  optional trailing colon) is a pure separator between two usage forms,
  contributing no text to either. `is_bare_or_form_separator`
  (`mandible-extract/src/help_text/sections/usage.rs`) recognizes the
  shape; `scan_usage_section`
  (`mandible-extract/src/help_text/sections/mod.rs`) consumes the line
  without appending it anywhere and forces the next physical line to
  start a fresh entry, however that line is itself shaped. Two distinct
  symptoms shared one cause: an unindented bare `or` (at or below the
  usage block's base indent) previously hit the "content doesn't read as
  a usage fragment" rule and ended the whole block there, dropping every
  line after it (`update-catalog`, `aria_read_log`,
  `mariadb-tzinfo-to-sql`, `mysql_tzinfo_to_sql`); an indented one fell
  through every other check and was glued onto the end of the prior
  form's last token (`sg_luns`, `sg_test_rwbuf`). Distinct from S-107
  (`or:` still carrying real content after the colon on the same line),
  which this fix leaves untouched.
- fleet: `bare-or-usage-separator` (`xtask/src/detector/
  bare_or_usage_separator.rs`), wired into `xtask coverage`'s aggregate and
  modeling both symptoms (truncation and gluing) as one cause, reads
  **6 tools / 6 findings before, 0/0 after** in a full-`PATH` sweep of 2319
  tools — clearing the five-tool bar with a quotable, reproducible number.
  Not calibratable against the seed-2/4/5/6 audit (no labelled member).
  Ratchet-gated at zero in `coverage --check` alongside
  `usage-spelling-duplicates-table-row`. `update-catalog`'s repair also
  shows in a full-`PATH` sweep-diff as a `--remove` flag gain with zero
  losses; the other five tools' fix is text-only (a `usage` form, and for
  `mariadb-tzinfo-to-sql`/`mysql_tzinfo_to_sql`/`aria_read_log` a
  positional their second form names), invisible to sweep-diff's
  flag-keyed fingerprint; `sg_luns`'s is confirmed via its corpus fixture.

### S-113: usage-derived spelling duplicates a table row that already has it

- id: S-113
- looks like: |
      Usage: icupkg [-h|-?|--help ] ...
      ...
      -h or -? or --help    print this message and exit
- tools: date, icupkg, jcmd, piconv, ssh-copy-id
- handling: Fixed. `flag_spelling_already_present`
  (`mandible-extract/src/help_text/sections/usage.rs`) decides whether a
  usage-only spelling duplicates a spelling an option-table row already
  has, but checked only that row's *primary* `short()`/`long()` pick —
  the first single-dash one-character spelling, for `short()` — not every
  spelling the row carries. `icupkg`'s `-h, -?, --help` row reports
  `short() == Some('h')`, so the usage line's own `-?` token read as
  absent and was re-added as its own bare, undescribed duplicate entity.
  Now checks every spelling on the row.
- fleet: `usage-spelling-duplicates-table-row`
  (`xtask/src/detector/usage_spelling_duplicates_table_row.rs`) is not
  calibratable against the seed-2/4/5/6 audit (no labelled member). Five
  tools in a full-`PATH` sweep-diff, zero losses: `date` (`--universal`),
  `icupkg` (`-?`), `jcmd` (`-h`), `piconv` (`-c`), `ssh-copy-id` (`-?`) —
  each duplicate confirmed still present via its rightful multi-spelling
  row in the same sweep's fingerprint, 2026-09-05.

### S-114: bulleted subcommand list under a sub-heading inside Description

- id: S-114
- looks like: |
      Description:
        Manage local and global configuration.

        Subcommands:

        - list: List the active configuration (or from the file specified)
        - edit: Edit the configuration file in an editor
        - debug: List the configuration files and values defined under them
- tools: pip3
- handling: Open, not implemented. `pip3 config`'s six actions (`list`, `edit`, `get`,
  `set`, `unset`, `debug`) sit as `- name: description` rows under a
  `Subcommands:` sub-heading indented two columns inside the `Description:`
  prose block, rather than under a top-level `Commands:`-style heading
  (spec §7 Tier B rule 6). No recognizer in the layout parser fires on a
  bulleted list nested inside prose, so none of the six reach the tree
  (`corpus/pip3/24.0`, whose `config` node carries no `subcommands`
  key at all). Distinct from S-013's wrapped-description-line guard: this
  is a real, explicitly-labelled subcommand list, just at an indent and
  inside a section the current heading scan never descends into. Not
  implemented: AGENTS.md §3.1 requires a new recognizer to move at least
  five tools fleet-wide before it ships, and this shape has one motivating
  tool so far.
- fleet: not fleet-measurable (`xtask coverage` probes root nodes only); 1 confirmed
  instance, 2026-09-05. `description-subcommands-list`
  (`xtask/src/detector/description_subcommands_list.rs`) generalizes the shape.

### S-115: a parent's own usage form names a child, unused as that child's usage

- id: S-115
- looks like: |
      Usage:
        pip3 config [<file-option>] list
        pip3 config [<file-option>] [--editor <editor-path>] edit
        pip3 config [<file-option>] get command.option
        pip3 config [<file-option>] set command.option value
- tools: pip3
- handling: Open, not implemented. Each of `config`'s usage forms after the bare
  `list`/`edit` ones opens with the parent's own name, then a child's name
  (`get`, `set`, `unset`), then that child's own operands — the parent's
  USAGE block is effectively documenting each child's invocation inline,
  one form per child. Nothing today reads a usage form whose first word
  after the tool name is a child's own name as that child's own usage;
  found while reading `pip3`'s usage forms for S-114 above, not from a
  fleet sweep. Related to, but distinct from, S-114: this shape needs the
  child to already exist as a node (from S-114 or a `Commands:` heading)
  before there is anywhere to attach the usage to. Not implemented, for the
  same AGENTS.md §3.1 reason as S-114.
- fleet: not measured

### S-116: a single-dash spelling glued to a comma

- id: S-116
- looks like: |
      -Wa,<options>            Pass comma-separated <options> on to the assembler.
      -Wl,<options>            Pass comma-separated <options> on to the linker.
- tools: gcc, g++, cc, c++, cpp, c89, c99, aarch64-linux-gnu-gcc, aarch64-linux-gnu-g++,
  aarch64-linux-gnu-cpp, clang, clang++, clang-cpp-18, and their versioned
  aliases (23 tools total)
- handling: A single-dash spelling whose first character is a letter, followed by one or
  more letters and then a comma, is the whole spelling up to the comma; the
  value follows the comma. `-Wa`, `-Wp` and `-Wl` used to truncate to `-W`,
  folding all three rows' descriptions onto one entity. `xtask detector`'s
  `comma-glued-option-value`
  (`xtask/src/detector/comma_glued_option_value.rs`) generalizes this shape
  fleet-wide.
- fleet: detector fires on 23 tools, over a 2265-tool sweep, 2026-09-05. The
  fix moved 23 tools with zero losses on the same sweep. Seed-7 calibration
  (`--seed 7 --fixture-version '*'`) verdict REPAIRED: 0 true positives, 1
  false negative (`aarch64-linux-gnu-g++-13`), 1 true negative, 2026-09-06.

### S-117: a spaced single-dash long option with an uppercase flag letter

- id: S-117
- looks like: |
      -Xassembler <arg>        Pass <arg> on to the assembler.
      -Xpreprocessor <arg>     Pass <arg> on to the preprocessor.
- tools: gcc, g++, clang and the same compiler family S-116 lists; mksquashfs, sqfstar
- handling: `-Xassembler` used to truncate to `-X` valued `"assembler"`, with `<arg>` left
  unconsumed. `repair_single_dash_long_options` refused any token carrying
  an uppercase letter, its only signal against the GCC/Clang glued-value
  convention (`-DMACRO`). `spaced_value_placeholder`
  (`mandible-extract/src/help_text/sections/repair.rs`) now admits an
  uppercase-led name when the row keeps its value one space away, angle-
  or bracket-delimited, never a wider column gap: a wider gap (`ld`'s
  `-Bgroup`) is indistinguishable from the glued-value convention's own
  row and stays an honest miss. `xtask detector`'s `spaced-single-dash-long`
  matches the same one-space bound.
- fleet: 0 tools, 0 findings, 2026-09-06. Was 40 tools, 381 findings before the
  detector's own bound was narrowed to match the repair's evidence. The fix moved 25
  tools, the gcc and clang families plus mksquashfs and sqfstar, with 0 losses on a
  full-`PATH` sweep. Seed-7 calibration verdict REPAIRED: 0 true positives, 1 false
  negative (`aarch64-linux-gnu-g++-13`), 1 true negative, all four self-checks held,
  2026-09-06.

### S-118: a single-dash spelling that is nothing but a run of `#`

- id: S-118
- looks like: |
      -###                     Like -v but options quoted and commands not executed.
- tools: the same compiler family S-116 lists (23 tools)
- handling: A run of nothing but `#` after a single dash is the whole spelling. `-###`
  used to stop at the first `#`, truncating to `-#` with a fabricated
  value `##`. `xtask detector`'s `hash-in-spelling`
  (`xtask/src/detector/hash_in_spelling.rs`) generalizes this shape
  fleet-wide.
- fleet: detector fires on 23 tools, over a 2265-tool sweep, 2026-09-05. The
  fix moved the same 23 tools as S-116, in the same commit, with zero
  losses on the same sweep. Seed-7 calibration (`--seed 7 --fixture-version
  '*'`) verdict REPAIRED: 0 true positives, 1 false negative
  (`aarch64-linux-gnu-g++-13`), 1 true negative, 2026-09-06.

### S-119: a value spec with one bracket nested inside another

- id: S-119
- looks like: |
      -e[CHAR[WIDTH]], --expand-tabs[=CHAR[WIDTH]]
      --enable-tftp[=<intr>[,<intr>]]
- tools: pr, fzf, fzf-tmux, dnsmasq, arptables, arptables-nft, iptables,
  iptables-legacy, iptables-nft, iptables-translate, ip6tables,
  ip6tables-legacy, ip6tables-nft, ip6tables-translate, less, pager,
  zstd, zstdcat, zstdmt, unzstd, zstdless, uuidd (22 tools total)
- handling: A value spec's bracket matcher stopped at the row's first `]`, so a bracket
  nested inside another lost its own closing bracket and any long alias
  glued after it (`pr`'s `-e[CHAR[WIDTH]]` lost `--expand-tabs` and one
  `]`). Brackets are now matched by nesting depth: one group with exactly
  one nested pair, nothing more, matched whole. `xtask detector`'s
  `nested-bracket-value`
  (`xtask/src/detector/nested_bracket_value.rs`) generalizes this shape
  fleet-wide.
- fleet: detector fires on 22 tools, over a 2265-tool sweep, 2026-09-05. The
  fix moved 22 tools with zero losses on the same sweep. Seed-7 calibration
  (`--seed 7 --fixture-version '*'`) verdict REPAIRED: 0 true positives, 1
  false negative (`pr`), 1 true negative, 2026-09-06.

### S-120: a docopt bracket row's own trailing choice list

- id: S-120
- looks like: |
      [    --units [Number]r|R|h|H|b|B|s|S|k|K|m|M|g|G|t|T|p|P|e|E ]
      [    --configreport log|vg|lv|pv|pvseg|seg ]
- tools: the whole lvm2 tool family: lvchange, lvconvert, lvcreate, lvdisplay,
  lvextend, lvmconfig, lvmdiskscan, lvmsadc, lvmsar, lvreduce, lvremove,
  lvrename, lvresize, lvs, lvscan, pvchange, pvck, pvcreate, pvdisplay,
  pvmove, pvremove, pvresize, pvs, pvscan, vgcfgbackup, vgcfgrestore,
  vgchange, vgck, vgconvert, vgcreate, vgdisplay, vgexport, vgextend,
  vgimport, vgimportclone, vgmerge, vgmknodes, vgreduce, vgremove,
  vgrename, vgs, vgscan, vgsplit (43 tools total)
- handling: A docopt bracket row's own trailing bare `|`-separated choice list never
  attached as the flag's `choices`, whether it followed a bracketed
  placeholder (`--units`) or stood in for the whole value spec
  (`--configreport`). Scoped to the docopt bracket-row shape alone: an
  identical `word|word` fragment on an ordinary row is at least as often
  an alternative-value-type placeholder (`pkg-config`'s own
  `--personality=triplet|filename`) as a real choice list, and nothing
  about the shape alone tells the two apart. `value_name` keeps the raw
  text unchanged; this only adds structure. `xtask detector`'s
  `choices-after-optional-placeholder`
  (`xtask/src/detector/choices_after_optional_placeholder.rs`) generalizes
  this shape fleet-wide.
- fleet: detector fires on 43 tools, over a 2265-tool sweep, 2026-09-05. The
  fix moved 43 tools with zero losses on the same sweep. Seed-7 calibration
  (`--seed 7 --fixture-version '*'`) verdict REPAIRED: 0 true positives, 1
  false negative (`pvdisplay`), 1 true negative, 2026-09-06.

### S-126: unheaded example block folds onto the preceding flag's description

- id: S-126
- looks like: |
      -p PID, --pid PID  Trace this pid only

        ./nfsslower         # trace operations slower than 10ms
        ./nfsslower -j 1    # ... 1 ms, parsable output (csv)
- tools: nfsslower-bpfcc
- handling: Fixed. `flag_rows::example_block_starts_at` reads a deeper-
  indented run of shell-invocation lines (`./`-prefixed, plus a real flag
  token or a `#` comment) right after a flag's own described row, and
  ends the row's continuation there instead of folding the block in.
  `must_not_describe` (`xtask/src/corpus/mod.rs`), the mirror of
  `must_not_contain_flags`, asserts the negative claim no other field
  could state.
- fleet: `examples-block-contaminates-last-flag`
  (`xtask/src/detector/examples_block_contaminates_last_flag.rs`) fell
  from 1 tool/1 finding to 0/0 in a full-`PATH` sweep, 2026-09-05: 0 losses.
  Seed-7 calibration (`--seed 7 --fixture-version '*'`) verdict REPAIRED: 0
  true positives, 1 false negative (`nfsslower-bpfcc`), 1 true negative,
  2026-09-06.

### S-127: positional's own description sits in a block right under the usage line

- id: S-127
- looks like: |
      invoke-rc.d [options] <basename> <action> [extra parameters]

        basename - Initscript ID, as per update-rc.d(8)
        action   - Initscript action. Known actions are: ...
- tools: invoke-rc.d
- handling: Fixed. `usage::apply_positional_description_block` reads the
  block right under the usage line, matches each row's name against a
  positional the usage line already recovered, and attaches the rest as
  that positional's own description; a same-indent row with no `-`
  separator ends the block without discarding what was already read.
  `must_describe_positional` (`xtask/src/corpus/mod.rs`), the positional
  analogue of `must_describe`, asserts it.
- fleet: `positional-description-block`
  (`xtask/src/detector/positional_description_block.rs`) fell from 1
  tool/2 findings to 0/0 in a full-`PATH` sweep, 2026-09-05: 0 losses.
  Seed-7 calibration (`--seed 7 --fixture-version '*'`) verdict REPAIRED: 0
  true positives, 1 false negative (`invoke-rc.d`), 1 true negative,
  2026-09-06.

### S-128: usage line's dash-prefixed generic placeholder invents a flag

- id: S-128
- looks like: |
      usage: makeconv [-options] files...
- tools: makeconv, cpan, enc2xs, h2ph, libnetcfg, ptar, ptardiff, splain,
  lshw, xauth, xev, xkill, xwininfo, genbrk, gencfu, gencnval, gendict,
  gensprep, icuexportdata, pkgdata, aarch64-linux-gnu-strip, strip, elfedit,
  objdump, readelf
- handling: Fixed. `option(s)` and `<option(s)>` are placeholders too
  (`is_option_list_placeholder` drops a trailing `(s)`), and a name written
  `in-file(s)` is an operand kept as written, not marked repeatable.
  `usage::is_dash_prefixed_option_list_placeholder` reads
  a usage token's first word, dash stripped: `options`/`option`/`opts`,
  the same closed set `is_option_list_placeholder` already reads with no
  leading dash, dropped before it ever reaches the flag grammar rather
  than read as a spelling plus a glued value. Catches the plain form
  (`[-options]`), perl's nested `[-OPTIONS [-MORE_OPTIONS]]`, and X11's
  trailing-ellipsis `[-options ...]`, since only the first word is
  compared.
- fleet: `generic-option-placeholder-flag`
  (`xtask/src/detector/generic_option_placeholder_flag.rs`) fell from 20
  tools/20 findings to 0/0 in a full-`PATH` sweep, 2026-09-05: 20 flags
  corrected (18 invented flags dropped, 2 value names repaired), 0 losses.
  Seed-7 calibration (`--seed 7 --fixture-version '*'`) verdict REPAIRED: 0
  true positives, 1 false negative (`makeconv`), 1 true negative,
  2026-09-06.

### S-129: command row's argument placeholder rejects the whole name field

- id: S-129
- looks like: |
      list-units [PATTERN...]             List units currently in memory
      start UNIT...                       Start (activate) one or more units
- tools: systemctl, systemd-creds, systemd-analyze, systemd-hwdb,
  systemd-id128, busctl, hostnamectl, localectl, loginctl, networkctl,
  parted, resolvectl, timedatectl, varlinkctl, appstreamcli
- handling: Fixed. `emit_subcommands` first tries the whole name field as
  a command name (unchanged); when that fails the shape test, it now
  tries the field's own leading token instead, and accepts it only when
  everything after it is nothing but uppercase-led placeholders
  (`command_name_with_operand_placeholders`) — never a lowercase
  continuation word, so a genuine dropped description is never
  laundered into an operand. The placeholder text is kept verbatim as
  the node's own `usage` line rather than parsed into positional
  entities, since the shapes vary too widely to name each operand
  without guessing. `docs/design.md` §7 Tier B rule 7 still applies to
  the name alone.
- fleet: `command-row-argument-placeholder`
  (`xtask/src/detector/command_row_argument_placeholder.rs`) fell from
  11 tools/90 findings (measured against the unfixed parser on the
  15-tool systemd/util set the fix targets) to 3 tools/12 findings
  fleet-wide in a full-`PATH` sweep, 2026-09-05: 15 tools gained
  subcommands, 0 losses. The 3-tool residual is unrelated tools this fix
  does not reach; not investigated further. Seed-7 calibration
  (`--seed 7 --fixture-version '*'`) verdict REPAIRED: 0 true positives, 1
  false negative (`systemctl`), 1 true negative, 2026-09-06.


### S-130: choices read from the placeholder repeat in the placeholder too

- id: S-130
- looks like: |
      [    --units [Number]r|R|h|H|b|B|s|S|k|K|m|M|g|G|t|T|p|P|e|E ]
      [    --configreport log|vg|lv|pv|pvseg|seg ]
- tools: the whole lvm2 tool family: lvchange, lvconvert, lvcreate, lvdisplay,
  lvextend, lvmconfig, lvmdiskscan, lvmsadc, lvmsar, lvreduce, lvremove,
  lvrename, lvresize, lvs, lvscan, pvchange, pvck, pvcreate, pvdisplay,
  pvmove, pvremove, pvresize, pvs, pvscan, vgcfgbackup, vgcfgrestore,
  vgchange, vgck, vgconvert, vgcreate, vgdisplay, vgexport, vgextend,
  vgimport, vgimportclone, vgmerge, vgmknodes, vgreduce, vgremove,
  vgrename, vgs, vgscan, vgsplit (43 tools total)
- handling: Fixed. S-120's own fix attaches a docopt bracket row's trailing
  `|`-list as `choices` without touching `value_name`, which is right when
  a bracketed placeholder introduces the list (`--units [Number]`) and
  wrong when the list stands in for the whole value spec
  (`--configreport`, `--driverloaded`): the same text then sits in both
  fields, and the rendered screen prints it twice.
  `value_name_duplicates_its_own_choices`
  (`mandible-extract/src/help_text/sections/emit.rs`, mirrored in
  `usage.rs` for the synopsis path) drops `value_name` when it is nothing
  but `choices` rejoined with `|`, in the same order. Dropped rather than
  replaced with a generic placeholder, since `choices` already carries the
  full enumeration and a placeholder would tell the reader nothing new.
  `must_not_value_name` (`xtask/src/corpus/mod.rs`), the value-name mirror
  of `must_not_describe`, asserts it on `corpus/pvdisplay/2.03.16`.
- fleet: `value-name-duplicates-choices`
  (`xtask/src/detector/value_name_duplicates_choices.rs`) reads 43 tools /
  195 findings with the fix reverted and 0/0 with it applied, on the same
  43-tool lvm2 family, 2026-09-06. Confirmed fleet-wide with a full-`PATH`
  sweep-diff: 43 tools show a `value_name`-only field change, 0 flags lost,
  0 flags gained.

### S-131: usage-synopsis flag whose value name holds a space

- id: S-131
- looks like: |
      usage: caffeinate [-disu] [-t timeout] [-w Process ID] [command arguments...]
- tools: caffeinate, bdftopcf; a full-`PATH` sweep also gave a fuller value
  name to cargo-deb, e2freefrag, rpc.gssd, ssh-copy-id and
  xdg-user-dirs-update, and dropped a fabricated positional duplicating a
  flag's own multi-word value on add-apt-repository, apt-add-repository,
  asan_symbolize and gdbus-codegen
- handling: Fixed. A usage bracket group of one flag spelling followed by
  two or more plain words with nothing else in the group
  (`usage::multi_word_value_group`) reads the whole run of words as one
  value name, rather than the generic value reader's first-word-only
  read; `extract_positionals`'s own token loop tracks the flag's own
  still-open bracket depth so the second word is never read as an
  unrelated ALL-CAPS positional. `must_value_name` asserts the whole name
  survives.
- fleet: `usage-bracket-group-multiword-value`
  (`xtask/src/detector/usage_bracket_group_multiword_value.rs`) found 0
  tools/0 findings in a full-`PATH` sweep of 2319 tools, 2026-09-06 —
  `caffeinate` is macOS-only and not installed there. `sweep-diff` against
  the unfixed parser found 10 tools gained or corrected a value name, 0
  losses. Below the five-tool bar on this box's own sweep; shipped as the
  maintainer's own named item, issue #135.

### S-132: usage line's trailing bracket group of two or more words

- id: S-132
- looks like: |
      usage: caffeinate [-disu] [-t timeout] [-w Process ID] [command arguments...]
- tools: caffeinate, bdftopcf
- handling: Fixed. The primary usage line's own trailing bracket group,
  when it holds two or more real words (an ellipsis marker never counts
  as one), something stands between the program name and it, and another
  group on the line already shows the S-131 shape, becomes one variadic
  positional (`usage::recover_trailing_multiword_operand`). That last
  requirement is load-bearing: a full-`PATH` sweep found two false alarms
  without it, `luksformat`'s `[ mkfs options ]` and `xauth`'s `[command
  arg ...]`, neither a real fixed operand name. `must_contain_positionals`
  asserts the two-word name.
- fleet: `trailing-bracket-group-multiword-operand`
  (`xtask/src/detector/trailing_bracket_group_multiword_operand.rs`) found
  0 tools/0 findings in a full-`PATH` sweep of 2319 tools, 2026-09-06 —
  `caffeinate` is macOS-only and not installed there. `sweep-diff` against
  the unfixed parser found `bdftopcf` gained its only real positional, 0
  losses. Below the five-tool bar on this box's own sweep; shipped as the
  maintainer's own named item, issue #135.

### S-133: one option's literal choices, one row per value, never folded

- id: S-133
- looks like: |
      -tl or --type l   output for little-endian/ASCII charset family
      -tb or --type b   output for big-endian/ASCII charset family
      -te or --type e   output for big-endian/EBCDIC charset family
- tools: icupkg
- handling: Fixed (gated exception). `icupkg`'s three rows fold into one
  flag, `-t`/`--type`, with three literal choices, each keeping its own
  description (`help_text::sections::or_choice_fold::fold_or_joined_choice_rows`).
  Gated on the raw row's own literal text — the short spelling's glued
  tail equal to the long spelling's own value literal (`-tl` / `--type
  l`) — never on entity shape alone, so an unrelated same-spelling repeat
  (S-134's fused `pod2man` regression, an earlier issue #142 attempt) is
  never folded; `pod2man`'s `--lquote`/`--rquote` stay separate. Below
  the five-tool bar, shipped only because `corpus/icupkg/74.2`'s own
  `must_attach_choices` assertion now passes with a zero-loss sweep and
  the nine named controls held byte-identical. The fixture stays
  `[xfail]` for S-134's separate, still-open `-c`/`--copyright` defect;
  issue #142 stays open. The maintainer verified `-t l` binds
  the same way `-tl` does and accepted the current rendering; no parser
  change.

  A full-`PATH` sweep of icupkg alone reads its own flag count as
  `19 -> 17 (-2)`, which lands on the loss side of a sweep-diff by number
  alone — and is not a real loss. The two entities that disappear are the
  three unfolded `-t`/`--type` rows collapsing to one: three rows in, one
  row out, net `-2`. Nothing they carried is dropped — each row's own
  `l`/`b`/`e` value and its own description survive as that one flag's
  three `choices`, description-for-description, and the trailing
  "The output type defaults to the input type." sentence (originally
  folded onto the third row's own description by an unrelated
  continuation-join rule) rides along on the `e` choice's description.
  Read the count as three-rows-become-one, never as two flags vanishing.

  Fencing gap, recorded rather than worked around: with the fold disabled,
  `cargo run -p xtask -- corpus` reports `icupkg/74.2` as
  `xfail (as expected)`, not `FAIL` — `must_attach_choices["-t"]` does fail
  once disabled, but the fixture stays `[xfail]` for the separate,
  still-open `-c`/`--copyright` defect (S-134), so strict xfail has no
  clean-fixture transition to demand and the corpus gate stays green
  either way. A regression in this fold is therefore invisible to
  `cargo run -p xtask -- corpus`; the only fence that would catch one is
  `or_choice_fold.rs`'s own unit test,
  `icupkgs_three_type_rows_fold_into_one_flag_with_choices`. This is not
  changed — no new xfail-independent assertion is added, and
  the fixture's layout stays as-is.
- fleet: `choice-value-rows-unfolded`
  (`xtask/src/detector/choice_value_rows_unfolded.rs`) reads 8 tools / 12
  findings on a full-`PATH` sweep of 2319 tools, 2026-09-06, requiring
  both a short and a long spelling on every row so it never claims
  single-spelling collisions (S-117's `-Xassembler`/`-Xpreprocessor`
  family). Read by hand: only `icupkg` (`l`/`b`/`e`) is this shape.
  The rest are different shapes this detector cannot yet tell apart from
  it — `iptables`'s `-D`/`--delete` documents the *same* placeholder name
  (`chain`) on two invocation forms, not distinct choices; `expand`'s
  `-t`/`--tabs` accepts `N` or `LIST` as two value *types*, the same
  `pkg-config`-style ambiguity S-120's own handling notes; `-q`/`-qq` and
  `-t`/`-tt` are S-035's repeated-letter verbosity levels. Folding any of
  those into `choices` would misrepresent them. True count for this
  family alone: 1 tool, below the five-tool bar, fixed anyway as a gated
  exception.

### S-134: value-free `or`-joined alias, one-space description gap

- id: S-134
- looks like: |
      -c or --copyright include the ICU copyright notice
- tools: icupkg
- handling: Fixed. `find_or_alias_single_space_gap` is the last finder in
  `find_description_gap`'s chain, so it runs only when every other finder
  found nothing: a short flag, the word `or`, a bare `--long` spelling
  (no `=`, no bracket), then three or more plain alphabetic words with a
  lowercase first one. The description starts after the long spelling,
  so `-c` and `--copyright` are one value-free flag. A lone trailing
  token (`-m or --match-arch file.o`) is never enough, it stays that
  flag's value. The earlier relaxation (ending the spelling run at a
  `--long` followed by one space and a lowercase word) gave `--copyright`
  the value name `include` and fused `pod2man`'s `--lquote` and
  `--rquote`; this rule never touches the spelling run, only the cut
  point, and `pod2man` is unchanged. Issue #142.
- fleet: `or-joined-alias-single-space-gap`
  (`xtask/src/detector/or_joined_alias_single_space_gap.rs`) reads 4
  tools / 4 findings on a full-`PATH` sweep of 2319 tools, 2026-09-06,
  requiring a genuine double-dash long spelling (never a second short
  flag in a three-way `or` chain, S-099's own `-h or -? or --help`) and a
  bare lowercase first description word (never a value, `-m or
  --match-arch file.o`'s own shape). Below the five-tool bar. Ship
  nothing; the fixture stays `[xfail]`. A relaxation was built and refused: ending
  the spelling run at a `--long` followed by one space and a bare lowercase
  word joined `-c, --copyright` but still gave it the fabricated value name
  `include`, so it failed its own acceptance test, and it fused `pod2man`'s
  `--lquote` and `--rquote` into one entity, the shape `must_keep_separate`
  exists to forbid. Narrowing it to value-free spellings did not stop the
  fusion. Refused rather than shipped (issue #142).
  Fixed in the full-`PATH` sweep of 2270 tools: `icupkg` gains `-c,
  --copyright` and `genrb` gains `-R, --omitCollationRules` (the same
  row shape), no losses.

### S-135: usage line's tab-indented continuation folds in unpunctuated

- id: S-135
- looks like: |
      usage: makeconv [-options] files...
      	read .ucm codepage mapping files and write .cnv files
- tools: makeconv, genbrk, gencfu, gencnval, gendict, icuexportdata, pkgdata
- handling: Fixed. `looks_like_unpunctuated_description_continuation`
  (`mandible-extract/src/help_text/sections/heading.rs`) drops a
  literal-tab hanging continuation that reads as plain English with no
  invocation grammar, even with no terminating period —
  `is_prose_sentence`'s own hanging-indent guard (S-003) requires one.
  Gated on the literal tab, not indentation alone, so `unzip`'s own
  genuine, two-space-indented continuation stays untouched. Dropping the
  fold lets `recover_primary_tail_operands` read the primary entry as
  one physical line again, recovering `makeconv`'s own `files` tail
  operand as a side effect. `must_not_contain_usage_text` states the
  usage half of the defect.
- fleet: `usage-text-continuation-fold`
  (`xtask/src/detector/usage_text_continuation_fold.rs`) fell from 7
  tools/7 findings to 0/0 in a full-`PATH` sweep, 2026-09-06: 7 tools
  gained a clean usage line and, for makeconv, one recovered positional,
  0 losses.

### S-136: usage line's `X1 [X2 ...]` tail is one variadic positional

- id: S-136
- looks like: |
      Usage: apt-sortpkgs [options] file1 [file2 ...]
      Usage: apt-mark [options] {auto|manual} pkg1 [pkg2 ...]
- tools: apt-sortpkgs, apt-extracttemplates, apt-mark
- handling: Fixed (issue #141). `recover_primary_tail_operands`
  (`mandible-extract/src/help_text/sections/usage.rs`) collapses the
  recovered run's own trailing pair to one repeatable operand, named by
  the shared stem, when the second name is the first's own name with the
  next integer, bracketed and ellipsis-marked — narrower than the
  `multi-operand-usage-tail` ambiguity (S-109) an earlier attempt declined, since the
  numbering is evidence a bare tail lacks. The collapse is exempt from
  both the `[options] command` ambiguity guard and the no-earlier-group
  guard, since the numbering removes the ambiguity either guard exists to
  catch; `apt-extracttemplates` has no earlier group at all and still
  collapses. `numbered-variadic-usage-tail`
  (`xtask/src/detector/numbered_variadic_usage_tail.rs`) generalizes the
  shape fleet-wide as a local, independent copy of the same grouping and
  operand parsing, not an import.
- fleet: 3 tools/3 findings on a full-`PATH` sweep, below the five-tool
  floor a fix must clear. Shipped anyway as a maintainer-named exception
  (docs/design.md §16, issue #141): the fixture promotes out of `[xfail]`
  with a zero-loss sweep-diff and all nine control screens byte-identical.

### S-137: lvm2 invocation forms read as section headings

- id: S-137
- looks like: |
      Create a raid1 or mirror LV.
      lvcreate -m|--mirrors Number -L|--size Size[m|UNIT] VG
      	[ --type raid1|mirror ] (implied)
- tools: the whole lvm2 tool family (docs/shapes.md S-130's 43 tools);
  gains confirmed on lvconvert, lvcreate, lvextend, lvresize, vgreduce
- handling: Fixed. Each invocation form is a prose sentence, a usage
  line naming the form's own flags, then tab-indented option rows.
  `sections::looks_like_invocation_form_head` (heading.rs) admits a head
  naming more than one flag, which `stanza_description_above` (S-012)
  required only one of before, so the prose sentence becomes the option
  rows' group and the head line survives as its own `usage` entry. The
  unlabelled-synopsis entry point defers such a form outright rather
  than fold its rows into a display string, unless the form's own
  continuation is a parenthesized alternation group (`pvchange`'s first
  form), which only that fold path still reads.
  `grammar::bracket_flag_row_content` also now tolerates one trailing
  parenthetical remark (`[ --type linear ] (implied)`), or `--type`
  stays unrecovered. `corpus/lvcreate/2.03.16` promoted out of `[xfail]`;
  `corpus/vgcfgrestore/2.03.16` re-blessed, gaining the one usage form
  it was missing with no other change.
- fleet: `invocation-form-head-as-flag-group`
  (`xtask/src/detector/invocation_form_head_as_flag_group.rs`), gated on
  raw evidence a real label was actually discarded (not merely that a
  group looks invocation-shaped, which `pydoc3`'s own correct
  no-description fallback and `pvck`'s unterminated "Repair LVM headers
  and metadata on a device" both do), reads 2 tools (lvchange, lvcreate)
  / 99 findings on this box's own installed subset of the 43-tool
  family with the fix reverted, and 0/0 with it applied. Confirmed
  fleet-wide with a full-`PATH` sweep-diff of 2269 tools, 2026-09-06: 0
  flags lost, 23 flags gained across lvconvert, lvcreate, lvextend,
  lvresize and vgreduce.

### S-139: a single-dash spelling glued to a tab, carrying an interior uppercase letter

- id: S-139
- looks like: |
      -noI			do not compress inode table
      -noId			do not compress the uid/gid table (implied by -noI)
      -noD			do not compress data blocks
- tools: mksquashfs, sqfstar
- handling: Fixed, then superseded. `-noI` used to truncate to short `-n` valued
  `"oI"`. `shares_lowercase_prefix_with_sibling` first admitted a token whose
  swallowed name shared its lowercase-led prefix with a sibling row's own
  (`-noI`/`-noId`/`-noD`/`-noF`/`-noX` all sharing `"no"`), but it still refused
  `-pf`, `-ef` and every uppercase-led boolean row (`-Xhelp`, `-Xhc`). A later change
  deleted that function outright and replaced it with the table-level rule
  S-145: every S-139 table also passes the table test, so nothing is lost.
  `xtask detector`'s `glued-uppercase-shared-prefix`
  (`xtask/src/detector/glued_uppercase_shared_prefix.rs`) is kept as standing
  evidence that the outcome still holds; `single-dash-long-table` is the
  fleet-wide instrument now.
- fleet: superseded by S-145, 2026-09-07. Previously: the fix moved 2 tools,
  mksquashfs and sqfstar, 10 flags each, with 0 losses on a full-`PATH` sweep,
  2026-09-06.

### S-140: a description continuation line that begins with a dash

- id: S-140
- looks like: |
      get <JAIL> banip [<SEP>|--with-time]     gets the list of of banned IP
                                               addresses for <JAIL>. Optionally
                                               the separator character ('<SEP>',
                                               default is space) or the option '
                                               --with-time' (printing the times
- tools: fail2ban-client
- handling: Open. A command-table row's own wrapped description continues five lines
  down onto a physical line that opens, at the row's description column, with
  a dash-led token. The generic layout engine's heading fallback reads that
  continuation as a fresh flag row and promotes the row above it into the
  fabricated flag's group. `description-continuation-dash-flag-shape`
  (raw structural signal) and `description-continuation-dash-flag-value`
  (the fabricated flag's own bare-quote value) measure the two halves
  separately.
- fleet: shape detector fires on 73 tools/283 findings on a full-`PATH`
  sweep, 2026-09-06; a candidate fix's own sweep-diff gained only
  fail2ban-client's one fabricated flag and lost 39 real flags across 23
  other tools, so the shape signal alone overclaims. The tree-artifact
  count, read from that same sweep-diff, is 1 tool. Both are below the
  five-tool floor. Not shipped; the fixture stays xfail with the counts
  in its reason.

### S-141: a command table's rows are multi-word command patterns

- id: S-141
- looks like: |
      restart [--unban] [--if-exists] <JAIL>   restarts the jail <JAIL> (alias
      set loglevel <LEVEL>                     sets logging level to <LEVEL>.
- tools: fail2ban-client, busctl, hostnamectl, localectl, networkctl,
  resolvectl, timedatectl
- handling: Open, refused three times. The name rule, one node per distinct
  leading word with each row's own pattern appended to that node's `usage`
  list, is NOT shipped: `emit_subcommands` still drops any row whose name
  field is not a single command-name-shaped word or a bare-word plus an
  ALL-CAPS-only placeholder run, so on fail2ban-client `set`, `get`, `add`,
  `unban` and `reload` recover no node at all. `command-pattern-table`
  (`xtask/src/command_pattern_table.rs`) stays as the instrument, reported and
  not gated.
  The three refusals, each with the names it invented, so a fourth attempt has
  the whole negative list:
  1. A first attempt read each token of a row's own name field as its own command and
     fabricated nine nodes on fail2ban-client: `logtarget`, `persistent`,
     `of`, `list`, `files`, `filter`, `for`, `back`, `failures`. Every one is a
     word cut out of a WRAPPED DESCRIPTION, not out of a name field.
  2. A second fixed the block boundary underneath (S-149) and deliberately did
     not retry the name rule. Every row of fail2ban-client's `Command:` table
     is read now, and its 10 single-word commands recover cleanly with no
     fabrication.
  3. A third built the rule behind a column-identity guard: a candidate row
     is admitted only when its name field begins at the block's own name
     column, on the reasoning that a wrapped description continuation begins
     at the description column by construction. The guard held on
     fail2ban-client, which gained exactly the four named targets (`add`,
     `get`, `reload`, `set`), and it FAILED elsewhere, because a prose line
     and a repeated program name can both begin at the name column. A
     full-`PATH` sweep-diff named six fabricated nodes on three tools:
     `options` on xauth, cut from the prose line `options are:`, which is a
     heading and not a command; `gprofng` on gprofng, the tool's own name cut
     from rows like `gprofng collect app`; and `attach`, `logs`, `respawn`,
     `rm` on claude, the first two cut from prose ("attach to an existing",
     "logs to a specific file path") and the last two matching no row at all.
     Column identity is a necessary condition and not a sufficient one.
  The bar for a fourth attempt: a guard that separates a table ROW from a
  prose line at the same indent, checked on xauth, gprofng and claude by name
  before any count is reported.
- fleet: 18 tools/224 findings on a full-`PATH` sweep, 2026-09-06.
  fail2ban-client holds 85 of them and 84 were read by hand and are genuine.
  Above the five-tool bar. Not shipped; the fixture's `min_subcommands = 14`
  floor documents the gap, currently 10. The third attempt's refused prototype would
  have taken fail2ban-client to 14, which is why a count alone can never
  admit this rule: the same build fabricated six nodes on three other tools.

### S-142: usage label glued to the program name, wrapped mid-bracket at column zero

- id: S-142
- looks like: |
      SYNTAX:mksquashfs source1 source2 ...  FILESYSTEM [OPTIONS] [-e list of
      exclude dirs/files]
- tools: mksquashfs, sqfstar
- handling: Fixed (issue #143), two shapes. `SYNTAX:` glues straight to the
  program name with no space, so a spelling `starts_with_usage_prefix` never
  matched and the whole two-line block read as leading description prose with
  no positional recovered; the label is now split off the program-name token
  it is glued to. The second line also continues an unclosed `[` group at
  column zero, which the old continuation rule missed because it read only a
  continuation's own first character and never a bracket depth carried over
  from the line above; the depth is carried now. The live binary prints its
  own absolute path after the label (`SYNTAX:/usr/bin/mksquashfs`) where the
  issue body quotes `SYNTAX:mksquashfs`, so the rule is written against the
  label, not against the spelling in the issue.
- fleet: `usage-label-glued-to-program-name`
  (`xtask/src/detector/usage_label_glued_to_program_name.rs`) reads 8
  tools/8 findings raw on a full-`PATH` sweep of 2323 tools, 2026-09-06;
  6 are `http`/`https` doc-URL false positives whose path basename
  coincides with the tool's own name, leaving 2 genuine hits (both
  squashfs-tools). `usage-open-bracket-continues-at-column-zero`
  (`xtask/src/detector/usage_open_bracket_continues_at_column_zero.rs`)
  reads 2 tools/2 findings raw; one is an ANSI-escape false positive from
  a colored banner, leaving 1 genuine hit. Both real counts are below the
  five-tool bar, so this ships as a maintainer-named exception (issue #143,
  docs/design.md §16): `corpus/mksquashfs/4.6.1` and `corpus/sqfstar/4.6.1`
  both promote out of `[xfail]`, the full-`PATH` sweep-diff is zero-loss and
  all nine named controls hold. Post-fix the first detector reads 6 tools/6
  findings (the six doc-URL false positives, both genuine hits gone) and the
  second 2 tools/2 findings (the ANSI false positive plus one hit outside
  squashfs-tools). 2026-09-13.

### S-143: a lowdown bullet row names a subcommand

- id: S-143
- looks like: |
      Main commands:

        · nix build - build a derivation or fetch a store
          path
- tools: nix (2.95.2-lix, Lix); no fleet member on this box
- handling: Fixed. lowdown's man-page-like renderer marks every entry
  with a `·` bullet, indented past the group heading, continuation lines
  indented past the bullet's own text. `rewrite_lowdown_bullets`
  (`mandible-extract/src/help_text/sections/bullets.rs`) strips the
  marker before layout analysis, and strips a leading `"<tool name> "`
  prefix from a command row, so the generic engine reads the rest as an
  ordinary `name - description` row. A group label lowdown wraps across
  two physical lines (`"Commands for upgrading or troubleshooting your
  Nix" / "installation:"`) is joined the same pass, gated on the joined
  label naming a command section.
- fleet: no nix, no Lix and no other lowdown-rendered tool is on this
  box's `PATH`; measured 0 tools on a full-`PATH` sweep, 2026-09-07.
  Shipped as a gated exception (docs/design.md §16): the fixture
  promotes out of `[xfail]`, all 30 subcommands and 9 flags recovered
  with correct groups and descriptions, and a full-`PATH` sweep-diff
  shows zero losses.

### S-144: a lowdown bullet row names an option

- id: S-144
- looks like: |
      · --print-build-logs / -L Print full build logs on
        standard error.

      · --option name value Set the Lix configuration
        setting name to value (overriding nix.conf).
- tools: nix (2.95.2-lix, Lix); no fleet member on this box
- handling: Fixed. Two repairs, both scoped to a row this parser already
  knows came from a lowdown bullet marker. A `/`-joined second spelling
  with a space on each side is rewritten to the ordinary comma-joined
  alias the flag grammar already reads. A run of one or more lowercase
  bare-word value names sitting between the spelling/alias run and the
  description's sentence start is wrapped in `<...>`, the same
  angle-bracket value notation `find_placeholder_boundary_gap` already
  reads. Both live in `bullets.rs` beside S-143's own repair.
- fleet: no fleet member on this box; measured 0 tools on the same
  full-`PATH` sweep, 2026-09-07. Shipped as a gated exception
  (docs/design.md §16) alongside S-143: `--print-build-logs` keeps its
  `-L` alias, `--verbose` keeps its `-v` alias, and `--option` carries
  value name `<name value>` with its full description, all in the same
  fixture's zero-loss sweep-diff.

### S-145: a single-dash-long table with no double-dash row anywhere

- id: S-145
- looks like: |
      -pf <pseudo-file>	add list of pseudo file definitions from <pseudo-file>
      -Xhelp			print compressor options for selected compressor
      -mem <size>		use <size> physical memory for caches
- tools: ffplay, mksquashfs, sqfstar, Xvfb, jdb, jrunscript, llvm-libtool-darwin-18,
  llvm-lipo-18, screen
- handling: A table whose rows are column-0 `-word` spellings, tab- or column-gap
  separated from their descriptions, with at least two rows carrying an
  unambiguous, uniformly-lowercase multi-character name and no `--long`
  row anywhere, admits every row's full token as the spelling, whatever
  its length and whatever its case
  (`help_text::sections::repair::repair_single_dash_long_options`). Fixes
  `-pf`/`-ef` (a one-character swallowed tail, below the ordinary
  two-character floor) and `-Xhelp`/`-Xhc`/`-Xbcj`/`-Xstrategy`
  (an uppercase-led name, refused by the ordinary case gate). The same
  repair now reads a tab-separated value placeholder regardless of case,
  so `-mem`, `-comp` and `-mkfs-time` keep their own value name instead
  of losing it. Replaces S-139's narrower sibling rule, which only
  covered a shared lowercase prefix. The two-row floor and the
  unambiguous-evidence requirement exist because a single ambiguous row
  (a short flag glued to a capitalized description word) cannot tell a
  table from a coincidence on its own; a bundled-short-flag document
  (digit- or case-mixed clusters) is excluded the same way. A later widening:
  `row_is_table_shaped`'s own gap test (tab or double-space) never fires
  on a table with no column padding at all — Xvfb's own headingless shape
  (S-165) — so a row's genuine `<...>`/`[...]` placeholder exactly one
  space after the name is now admitted as the same evidence
  (`-render [default|mono|gray|color]`, `-deferglyphs [none|all|16]`,
  `-multicast [addr [hops]]`), recovering their bracket values without
  widening the repair to bare, unbracketed words (still out of scope,
  S-117's own reasoning). The same widening moved five further tools from
  no value name to the tool's own literal text on a full-`PATH` sweep,
  every one checked against its own `--help`: `jdb -dbgtrace [flags]`,
  `jrunscript -encoding <encoding>`, `llvm-libtool-darwin-18 -arch_only
  <arch_type>`, `llvm-lipo-18 -arch <value>`, `screen -wipe [match]`. All
  five are gains, none a fabrication. One qualifier: `llvm-lipo-18`'s own
  raw line is `-arch <value> <value>`, two values, and only the first is
  recovered — a partial recovery, not a wrong one; the second value is
  information the IR does not model. A `--name` row that only
  mirrors a `-name` row of its own (`ffplay`'s `-help topic` beside
  `--help topic`) does not veto the no-`--long`-row gate
  (`long_row_mirrors_single_dash`), and a table row is exempt from the
  repeated-character refusal (`-ss pos`, whose tail repeats its letter).
  Fixes `-ss`, `-fs`, `-an`, `-vn`, `-sn`, `-vf`, `-af`, `-ar`, `-ac`
  (`corpus/ffplay/6.1.1-3ubuntu5-two-letter`); `-v loglevel` and `-f fmt`
  stay. Moved `ffplay`, `ffmpeg`, `ffprobe`, `lspci` (`-mm`),
  `winpr-makecert` (`-ss`) and `xkbprint` (`-ll`), each read against its
  own `--help`, 0 losses (sweep numbers in the fleet field).
- fleet: `single-dash-long-table` (`xtask/src/detector/single_dash_long_table.rs`)
  reads 14 tools/21 raw findings on a full-`PATH` sweep of 2323 tools, 2026-09-07,
  after the fix: unsquashfs, xkill, xev, setfont and others in the same
  single-dash convention still carry an unfixed member (`-rNUM`, `-Idirectory`,
  `-ll`, `-ps`, below the per-document evidence floor this fix requires), a
  documented lower bound rather than a further fix. The fix itself
  moved 2 tools, mksquashfs and sqfstar, plus recovered whole spellings and
  value names fleet-wide on unsquashfs, Xvfb, xkill, xev, xdpyinfo, xkbcomp,
  xkbevd, xkbprint, xlsatoms, xwininfo, screen, setfont, sg_map, jinfo, jdb,
  jrunscript, perlbug, perlthanks, ckbcomp, containerd-shim-runc-v2,
  javax2jakarta, llvm-libtool-darwin-18, llvm-lipo-18 and winpr-makecert,
  0 losses on a full-`PATH` sweep-diff of 2269 tools, 2026-09-07. All four
  self-checks hold. The placeholder-gap widening (above) clears
  the five-tool bar on its own evidence: 6 tools gained a value name —
  Xvfb, jdb, jrunscript, llvm-libtool-darwin-18, llvm-lipo-18 and screen —
  0 losses on a full-`PATH` sweep of 2323 tools, 2026-09-13. The
  mirrored-`--help` gate moved 6 tools (ffplay, ffmpeg, ffprobe, lspci,
  winpr-makecert, xkbprint), 0 losses on 2270 tools, 2026-10-03. No labelled
  member of this family exists in any audit
  seed; the self-checks are the only standing evidence.

### S-146: a flush heading or bare sub-label names no group

- id: S-146
- looks like: |
      Filesystem compression options:
      -b <block_size>		set data block to <block_size>
      Compressors available and compressor specific options:
      	gzip (default)
      	  -Xcompression-level <compression-level>
- tools: mksquashfs, sqfstar
- handling: A heading whose own rows sit at its own column, not indented under it,
  reached the headingless flags-block shortcut with no group at all,
  because that shortcut hardcoded `None`. A bare sub-label swallowed as a
  heading's own lone, undescribed entry (`gzip (default)` under
  `Compressors available and compressor specific options:`) was silently
  dropped the same way, since the label's own rows sit deeper than it and
  no scanner looked past a non-flag row into deeper indentation.
  `BodyScan::pending_bare_label` remembers either shape's own text and
  hands it to the very next headingless flags block as its group,
  gated on the label reading as a plausible group name, the row right
  after it showing a real column gap or a deeper-indented continuation
  (never a flat, undescribed value list), and never a label ending in a
  space directly before its own colon (a `:=` BNF production's own
  splitting artifact, never human-written). mksquashfs's ten `Xxx
  options:` headings and its five compressor sub-labels (`gzip`
  included, in source order) all now carry a group; `-Xcompression-level`
  is kept as one entry per compressor, the merge step's own concern.
- fleet: not separately counted; folds into every S-145 table's own count,
  and the fleet-wide sweep-diff below covers both parts of this fix
  together.

### S-147: a same-spelling merge picks one invocation form's value name

- id: S-147
- looks like: |
      [ --type linear ] (implied)
      [ --type striped ] (implied)
      [ --type raid1|mirror ] (implied)
- tools: lvcreate; a merge-step fix, so any tool whose node reaches
  `mandible_core::merge::merge_entity_bucket` with a same-spelling,
  same-value-kind bucket naming different literal values is covered
- handling: Fixed, twice. `lvcreate` reaches this bucket once per
  invocation form, each form naming its own value for `--type`.
  `merge_entity_bucket` picked one form's `value_name` by authority, so
  the rendered row showed `--type linear` beside the `raid1`/`mirror`
  form's own `choices`, dropping `striped`, `raid10`, `snapshot` and
  `thin` outright. A first fix unioned every distinct value name into
  `value_name` itself; ruled confusing (docs/design.md §16) since one
  flag then showed two lists. The bucket now renders one placeholder and
  one unioned `choices` list: every
  literal lowercase value, from a form's own `value_name` and from any
  `choices` it already carried, joins `choices`; a capitalised token
  stays the placeholder name; no placeholder is fabricated when every
  form named a literal. `mandible_extract`'s stanza-head recovery also
  now reads a leading flag's own bare usage-form value (`--type raid`,
  not just the bracketed `[ --type x ]` rows), so `--type` now carries
  thirteen values, not five. `must_value_name`/`must_attach_choices` pass
  vacuously on the raw, unrefilled tree; `must_value_names_after_root_refill`
  and `must_choices_after_root_refill` (`corpus/README.md`) simulate the
  real app's own root refill and are the fields that actually state the
  claim. Rows from one source document never share a bucket: a refill
  keeps each invocation form's `--type` row with its own value, and the
  union applies only across sources (docs/design.md §16, "Rows of one
  document are different rows").
- fleet: `same-spelling-fold-loss`
  (`xtask/src/detector/same_spelling_fold_loss.rs`), widened to also flag
  two same-identity entities that both take a value but name it
  differently, reads 233-234 tools / 720-721 findings on a full-`PATH`
  sweep of 2269 tools, 2026-09-07 (up from 184/635 before the widening).
  The coverage sweep never simulates the app's own background root
  refill, so its flag-count `sweep-diff` reads identical;
  the gain is confirmed instead by the corpus contract (fails before the
  fix, passes after) and by `mandible lvcreate`'s own rendered screen.

### S-148: an option-table row's value name repeats across several words

- id: S-148
- looks like: |
      --annotate WHAT KEY VALUE WHAT KEY VALUE WHAT KEY VALUE
                            Add annotation (may be used several times)
- tools: gdbus-codegen, pkcheck
- handling: `gdbus-codegen`'s own shape stays an open defect, the option-table
  sibling of S-131: its block-derived option-table reader wins over the
  usage-derived one for a flag documented in both places
  (`help_text/sections/mod.rs`'s "let the described version win"), and its
  own multi-word metavar row keeps only the first word, `WHAT`, rather
  than the whole repeated run.

  A narrower member of the same family, `pkcheck`'s
  `-d, --details=KEY VALUE`, a glued `=`-value spec written as two
  space-separated ALL-CAPS words where only the first survived
  (`take_glued_second_metavar_word`, `mandible-extract/src/help_text/
  grammar.rs`). Gated on both words reading as plain ALL-CAPS metavars
  and the second word being followed by a real column gap (2+ spaces, a
  tab, or the fragment's own end) — the same column-gap discipline
  S-157's `spaced_bare_word_value` uses, so a two-word cut can never eat
  the first word of a description that starts in the value column
  (`qemu-arm64-static`'s own ragged three-column table, whose own
  handling field records the same refusal for a different shape).
- fleet: `option-table-multiword-value-name`
  (`xtask/src/detector/option_table_multiword_value_name.rs`) still reads
  1 tool / 1 finding fleet-wide for `gdbus-codegen`'s own shape; below
  the five-tool bar, not fixed. `pkcheck`'s glued `=`-value
  sub-shape is a raw-shape upper bound of 1 tool over the 2301 frozen
  `audit/queue-captures`, also below the five-tool bar; fixed anyway as
  a gated exception (docs/design.md §16), narrowly scoped and zero-loss
  on the tools it was checked against. 2026-09-13.

### S-149: a centered ALL-CAPS group label sets a bare-word block's baseline

- id: S-149
- looks like: |
                                               BASIC
      start                                    starts the server and the jails
- tools: fail2ban-client
- handling: Fixed. `bare_block_end` took a bare-word block's baseline indent
  from its own first line; a centered ALL-CAPS group label opening the block
  sits far deeper than every real row, so the first real row dedented below
  it and the block ended unread. The baseline now skips a leading label (and
  every later one) instead. `split_entries` also skips a label rather than
  folding it into a neighboring entry's description. A dash-led wrapped
  continuation (S-140) could then defeat the block's own flag-row-resume
  rule; `is_wrapped_prose_continuation` now gates that check too.
- fleet: A full-`PATH` sweep of 2323 tools moved one tool, fail2ban-client:
  22 flags to 21 (the fabricated `--with-time`, S-140, gone), 11 subcommand
  nodes to 11 (5 fabricated fragments replaced by 5 real names). Zero flag or
  subcommand losses anywhere else in the fleet; zero gains anywhere else.
  `centered-label-baseline-tree` reads 4 tools/12 findings post-fix, reported
  not gated: 3 are fail2ban-client's own still-open `set`/`add` gap (S-141's
  name rule, not this fix), the rest are false alarms on text that merely
  resembles a label followed by a row. 2026-09-07.

### S-150: a usage label alone on its own line

- id: S-150
- looks like: |
      Usage:
       fdisk [options] <disk>         change partition table
       fdisk [options] -l [<disk>...] list partition table(s)
- tools: fdisk, pkcheck, pod2text, gdk-pixbuf-thumbnailer, dmsetup, dmstats,
  npm, nvim, bpftrace, fsck, pip3, renice, wall, zoxide
- handling: Fixed, in two places. In extraction, a label alone on its line
  contributed an entry whose whole content was the literal label text, and
  that empty entry also consumed the bracketed option run the real form
  carried underneath; `usage_block` now treats a bare label as a label and
  reads the lines below it as the forms. In the render layer,
  `mandible-tui/src/render/detail_pane/usage_form.rs` no longer prints the
  bare tool name for an entry that has no invocation text of its own. The
  two halves are separate because the label may be stripped either at parse
  time or left in the entry text, and a form that loses its label must still
  be read as the primary synopsis: `recover_primary_tail_operands` therefore
  treats the `usage:` prefix as optional rather than required, which is the
  cross-branch regression the integration merge surfaced (`nvim` lost its
  `file` operand until that was fixed).
  The first form under a bare label keeps its indentation, as every later
  form does, so the forms align (S-252).
- fleet: `bare-usage-label-form`
  (`xtask/src/detector/bare_usage_label_form.rs`) reads 0 tools/0 findings
  post-fix and is ratcheted there. The raw-shape upper bound counted before
  the fix was 300 tools. What actually moved on a full-`PATH` sweep of
  2323 tools, 2026-09-13: 39 flags GAINED across three tools that nobody had
  looked at — dmsetup 4 to 29, dmstats 8 to 20, npm 0 to 2 — every one of
  them documented inside the tool's own bracketed `Usage:` block, plus 25
  fixtures each losing exactly one usage entry whose content was the literal
  string `Usage:` or `USAGE:`. Zero subcommand movement, all nine named
  controls byte-identical.

### S-151: a usage form's leading word is a foreign program name

- id: S-151
- looks like: |
      Usage: /usr/bin/ranlib [options] archive
      Advanced usage:
      /usr/bin/perlthanks  [-v] [-a address] [-s subject]
- tools: gcc-ranlib-13, perlthanks, perlbug, qemu-riscv64-static and the
  qemu-*-static family
- handling: Fixed at the render layer, so the raw text the `t` pane shows is
  untouched. A usage form whose leading word names a program other than the
  node has that word replaced by the node's own name. The rule is NARROW on
  purpose, and an existing test is the fence: an absolute or relative PATH
  always qualifies, because a usage line's program position cannot hold a
  sibling's path, while a BARE word qualifies only when it is a prefix of the
  node's own name. `perlthanks` also gains a usage section it did not have at
  all, because a block whose form lines open with an absolute path was not
  recognized as a usage block. Refused by the narrowing, and named here as a
  miss rather than left silent: `tclobjnew-bpfcc`'s form opens `uobjnew`,
  which is neither a path nor a prefix, so `mandible tclobjnew-bpfcc` still
  renders `tclobjnew-bpfcc uobjnew [-h] ...`. The alternative — replacing any
  bare word — deletes a real word from the render (`egrep` under node `grep`)
  and AGENTS.md §3.9 forbids it.
- fleet: `usage-foreign-program-word`
  (`xtask/src/detector/usage_foreign_program_word.rs`) reads 253 tools/274
  findings post-fix on a full-`PATH` sweep of 2323 tools, 2026-09-13, which
  is the refused remainder: a leading bare word that is neither a path nor a
  prefix of the node name. Reported, not gated, because the fix is a render
  substitution and the counted shape is the text, not the tree. Zero flag
  losses and zero subcommand movement fleet-wide.

### S-152: a usage form carries its own trailing description

- id: S-152
- looks like: |
       fdisk [options] <disk>         change partition table
        gdk-pixbuf-thumbnailer [OPTION…] [INPUT FILE] [OUTPUT FILE] Thumbnail images
       /usr/bin/ranlib [options] archive
        Generate an index to speed access to archives
- tools: fdisk, gcc-ranlib-13, gdk-pixbuf-thumbnailer, nvim, vim.basic
- handling: Open. `grub-macbless` was checked and is
  NOT a member: its own description sits on its own physical line and
  already renders as its own `DESCRIPTION` section, correctly. The prose
  belongs to the form, not to the invocation, and it renders glued onto the
  end of the usage line: `mandible fdisk` shows `fdisk [options] <disk>
  change partition table`. Nothing is lost, so this is a presentation defect
  rather than an AGENTS.md §3.9 one. The cut is ambiguous in three different
  ways at once — a column gap separates the two on `fdisk` and `nvim`, a
  single space on `gdk-pixbuf-thumbnailer`, and a whole following physical
  line that still folds in on `gcc-ranlib-13` — so a rule needs all three
  cases at once or it will eat an operand.
  PROPOSAL: split the usage form at the point its own trailing run of
  groups reads as plain prose (no flag, no bracket/angle group, no
  ALL-CAPS word) rather than synopsis grammar, mirroring
  `is_prose_sentence`'s own word-count floor; keep the split half as the
  form's own trailing description rather than discarding it, so nothing
  currently rendered is lost, only relocated. COST: touches the same usage-
  form rendering path several other shipped shapes already narrow
  (S-108/S-151's foreign-program-word substitution, S-150's bare-label
  fold), so a regression here risks re-breaking several already-fixed
  tools at once — this needs the widest zero-loss sweep-diff of any item,
  not the narrowest. RISK: the column-gap cut (`fdisk`, `nvim`)
  and the single-space cut (`gdk-pixbuf-thumbnailer`) need different
  thresholds to both fire without one eating a real two-word operand name
  (S-132/S-154's own shape) or a docopt alternation tail.
- fixed in part: a usage form that introduces exactly one bare
  (unbracketed) flag and carries plain prose behind a wide gap hands that
  prose to the flag as its description (`vim.basic`'s `-t tag` and `-q
  [errorfile]`, `nvim`'s `-t <tag>`/`-q [errorfile]`). A two-space gap counts
  when it ends at the column a sibling form's wide gap already set
  (`-q [errorfile]  edit file ...`). The usage text keeps the prose, so
  nothing is dropped. `fdisk`, `gdk-pixbuf-thumbnailer` (no flag in the form)
  and the `ranlib` family stay under the open part below.
- fleet: `usage-form-trailing-description`
  (`xtask/src/detector/usage_form_trailing_description.rs`) reads 4
  tools/6 findings on the 162-fixture `corpus/` tree (not a full-`PATH`
  sweep), 2026-09-13: `fdisk`,
  `gcc-ranlib-13`, `nvim`, `vim.basic`. This crosses the five-tool floor
  once `gdk-pixbuf-thumbnailer` (confirmed by hand, not in `corpus/`) is
  added, but the detector itself does not yet count it: its own
  description is two words (`Thumbnail images`), below this detector's
  three-word floor, and both `gdk-pixbuf-thumbnailer`'s and
  `gcc-ranlib-13`'s descriptions open on a capitalized word, which the
  detector's plain-prose-word test (lowercase-led, matching
  `multiword.rs`'s own `plain_word`) refuses — `gcc-ranlib-13` still fires
  because six of its own seven words are lowercase, but the true fleet is
  larger than this detector honestly counts. No fix ships: the
  measured count alone does not clear the bar with confidence, and the
  zero-loss sweep-diff the gate also requires has not been run. `corpus/fdisk/2.39.3` and `corpus/gcc-ranlib-13/2.42`
  (existing, passing fixtures) each gained a one-line note pointing at
  this entry rather than a new `[xfail]` fixture, since both already pass
  their own contracts and demoting a passing fixture to note a
  presentation-only gap would be the wrong direction.

### S-153: a usage line's tail operands never reach the tree

- id: S-153
- looks like: |
      Usage: cache_repair [options] {device|file}
      usage: fc-scan [-bcVh] [-f FORMAT] ... [--help] font-file...
      Usage: lcf  [options] dest_file  src_dir
- tools: lsof, icupkg, cache_repair, fc-scan, apt-mark, jdeprscan, lcf, btrfs-convert,
  btrfs-image, btrfs-map-logical, btrfstune, dpkg-reconfigure, ffplay,
  llvm-bitcode-strip-18, llvm-install-name-tool-18, make-bcache, ntfscluster,
  ntfscp, ntfsfix, ntfsinfo, ntfsls, ntfsmove, ntfsundelete, ntfswipe,
  split-file-18, ucf, ucfr, xfs_growfs, xfs_repair, xfs_scrub,
  era_invalidate
- handling: A bare flag with an `<angle>` value (`--written-since <era>`)
  before a lone tail operand no longer blocks the walk (`era_invalidate`);
  a longer run stays refused as prose. Earlier handling: Fixed for the shapes evidence can settle, refused for the rest. A
  trailing operand run after a bracketed option run now reaches the tree as
  positionals: a brace alternation naming one operand becomes one positional
  keeping its source spelling and its members as choices (`{device|file}`), a
  single ellipsis-marked name becomes one repeatable positional
  (`font-file...`), and a flag paired with an ALL-CAPS value on the same line
  no longer ends the walk. The description-gap cut that ran before the walk
  also used a two-space gap, which truncated a line whose own operands are
  two-space padded. The `[options] command`
  ambiguity guard is narrowed to a closed vocabulary
  (`command`/`commands`/`subcommand`/`subcommands`/`cmd`/`action`/`verb`,
  `is_command_placeholder`) plus a repetition-marker check on the earliest
  operand: `lcf`'s own two-space `dest_file  src_dir` tail and `ntfscp`'s
  `device src_file dest_file` now reach the tree, since none of those words
  is in the vocabulary and none carries a repetition marker. REFUSED and
  still correctly silent: `apt`/`apt-cache`/`apt-cdrom`/`apt-config`/
  `apt-ftparchive`/`apt-get`'s own tail word is literally `command`, and
  `gcc`'s `[options] file...` carries the repetition marker, so both stay
  declined by the narrowed guard. The `ranlib` family (`ranlib`,
  `gcc-ranlib`, `gcc-ranlib-13`, `aarch64-linux-gnu-ranlib`,
  `aarch64-linux-gnu-gcc-ranlib{,-13}`) stays at zero positionals too, for an
  unrelated reason: their own `archive` operand sits on the usage line's
  *primary* physical line, but S-152's still-open trailing-description fold
  joins the very next physical line (`Generate an index to speed access to
  archives`) into the same usage entry, so `primary_synopsis_lines` reports
  two physical lines for that entry and this rule's own one-physical-line
  gate refuses the whole tail. `corpus/lcf/3.0043+nmu1` now asserts
  `dest_file`/`src_dir`; `corpus/gcc-ranlib-13/2.42` keeps its
  `must_contain_positionals = ["archive"]` unmet and stays `[xfail]` under
  S-152, not this shape.
- fleet: a raw-shape grep over `audit/queue-captures/` (2301 tools),
  2026-09-13: a usage line reading `<prog> [options]` followed by nothing but
  lowercase snake_case bare words to end of line is 36 tools; excluding the 6
  apt tools (closed-vocabulary tail) leaves 30. Tree-level, on a
  `--tools`-pinned sweep of those 30 plus the 6 apt tools plus the nine named
  controls (`git`, `gcc`, `aarch64-linux-gnu-g++-13`, `ar`, `pnpm`,
  `systemctl`, `tar`, `find`, `docker`), 2026-09-13: 24 of the 30 gain a
  positional (0 to 1-3 each, `ntfscp` gains 3), the 6-tool `ranlib` family
  stays at 0 (blocked by S-152, see above), all 6 apt tools stay at 0, and
  all nine controls are unchanged. Zero losses. `xtask corpus` over the full
  178-fixture tree also gains positionals on `bpftrace`, `mariadb-check`,
  `mariadb-repair`, `mariadbcheck` and `mkfs.bfs`, none of them in the named
  30, with zero fixtures newly failing. `multi-operand-usage-tail` (S-109)'s
  own count is expected to drop by the tools this narrowing newly resolves
  that its own detector also counted; an updated full-`PATH` number has
  not been measured.
- addition: two more licences for the tail walk, both of which fix the
  boundary so the earlier-group gate is not needed. (1) An end-of-options
  marker: a `[--]` group directly ahead of the run (`lsof`'s `[--] [names]`),
  or the run being itself a `[[--] word args...]` group (`lldb-server
  gdbserver`). (2) The run being alone on the last physical line of a wrapped
  synopsis whose earlier groups are all bracketed (`icupkg`'s tab-indented
  `infilename [outfilename]`). The `[--]` and `[-x [fl]]` groups never become
  operands. A positional with no description also takes it from the one
  indented table row that opens with its name and a column gap of two or more
  spaces (`names  select named files ...`), beside S-182's `name - text` form.
  Tools: lsof, icupkg, lldb-server. Fleet, full-`PATH` sweep of 2270 tools against the ebb3ef2 baseline: 19 positionals gained across 13 tools (gprof and its aarch64 twin `image-file` and `profile-file...`, icupkg 2, nc/nc.openbsd/netcat `destination` and `port`, derb `bundle...`, fakeroot/fakeroot-sysv/fakeroot-tcp `command`, grog `file...`, lsof `names`, tree `directory...`), each read against its raw `--help`; 0 flag, subcommand or positional losses; 14 positionals gained a description from their table row (msgattrib family, ngettext, podchecker, pstree, pygmentize, runcon, sg_emc_trespass); the nine controls are byte-identical.

### S-154: a bracketed multi-word operand becomes one positional per word

- id: S-154
- looks like: |
        gdk-pixbuf-thumbnailer [OPTION…] [INPUT FILE] [OUTPUT FILE] Thumbnail images
- tools: gdk-pixbuf-thumbnailer, mknod, accessdb, systemd-sysusers,
  systemd-tmpfiles, sg_format, udevadm, fzf-tmux
- handling: Fixed, then corrected. A FLAT bracket group holding several words
  is one operand whose name is the whole run, so `mandible
  gdk-pixbuf-thumbnailer` shows two positionals, `INPUT FILE` and `OUTPUT
  FILE`, where it showed three (`INPUT`, `FILE`, `OUTPUT`) before. The name
  keeps its source spelling, following S-097's ruling that a glued group is
  quoted as written. Flat means one bracket pair holding no `|` and no `<`,
  with any repetition marker at the group's own end
  (`systemd-sysusers`'s `[CONFIGURATION FILE...]` is one repeatable
  operand). The rule as first shipped tested no flatness at all, so it also
  fused a NESTED group, where each bracket pair names its own operand:
  `uniq`'s `[INPUT [OUTPUT]]` became one positional called `INPUT OUTPUT`
  and `env`'s `[COMMAND [ARG]...]` became `COMMAND ARG`, neither a name its
  tool documents. Fifteen tools read that way, `chroot`, `env`, `gettext`,
  `grub-menulst2cfg`, `inetutils-telnet`, `mkpasswd`, `nice`, `parted`,
  `patch`, `perror`, `ptx`, `split`, `sqlite3`, `telnet` and `uniq`. A
  nested group now reads exactly as it did before this rule existed, one
  operand per bracket pair, the inner ones optional
  (`bare_bracket_group_is_flat`, `mandible-extract/src/help_text/sections/
  multiword.rs`). The sweep that admitted the rule could not see this,
  because sweep-diff compared flags and subcommands and never positionals at
  the time; it now reports a positional-count gain/loss column and names
  each positional added or removed per tool.
- fleet: `trailing-bracket-group-multiword-operand` reads 0 tools/0 findings
  post-fix on a full-`PATH` sweep of 2323 tools, 2026-09-13, and is ratcheted
  there. `nested-bracket-group-fused-operand`
  (`xtask/src/detector/nested_bracket_group_fused_operand.rs`) counts the
  regression instead of the original defect and reads 15 tools/15 findings
  on the fused parser against 0 tools/0 findings on the corrected one, also
  ratcheted at zero. Zero flag losses, zero subcommand movement, all nine
  named controls byte-identical. `corpus/uniq/9.4` and `corpus/env/9.4`
  assert both words separately and refuse the fused name.

### S-155: an alternation value name becomes choices

- id: S-155
- looks like: |
      -C, --compression=(xz|none|auto)          grub-mkimage
          --crate-type <bin|lib|rlib|dylib|cdylib|staticlib|proc-macro>
          --edition <2015|2018|2021|2024|future>                        rustc
        -l {c,java,ruby,tcl}, --language {c,java,ruby,tcl}   tclobjnew-bpfcc
- tools: grub-mkimage, grub-mkstandalone, rustc, tclobjnew-bpfcc,
  javaflow-bpfcc, rubyobjnew-bpfcc, curl (brace/angle forms only where a
  choice reading holds — see the false-positive note below) and
  everywhere else the shape occurs on a full-`PATH` sweep (sg_inq, vgchange, ld, as, lto-dump, pkg-config, speedtest, awk,
  setterm, rustfmt, systemd-creds, hostnamectl, unshare, tail, od, size and
  the rest of 93 tools on a full-`PATH` sweep; apt-mark and cache_repair for
  the braced operand. The `{…}` mark also reaches every flag that already
  had choices and no name (lvcreate, pvscan, vgck, ssh-keygen, tcpdump,
  ethtool, icupkg)
  moved, PLACEHOLDER_FINDINGS findings)
- handling: Fixed. A value spec that is one delimited alternation of
  literal members, with no other token inside the delimiter, is that
  entity's `choices` (`help_text::sections::emit::alternation_choices`).
  Angle and paren forms split on `|` and require at least three members;
  brace splits on `,`, requires only two, and is gated to the argparse
  profile (`FrameworkProfile::argparse_subparser_quirk`, reused rather
  than adding a nineteenth profile field), since argparse's own
  `choices=` is a language-level declaration and no other convention in
  the capture set uses `{` as a value delimiter (checked by grep over
  `audit/queue-captures/*/0.std*`). The three-member floor on angle/paren
  exists because curl's own `-b, --cookie <data|filename>` is the
  identical two-member angle shape and is not a choice list: it describes
  the value's TYPE (a literal string, or a path), and a reader does not
  type `data` or `filename` themselves the way `xz`/`none`/`auto` are
  typed literally. Nothing about the shape alone tells the two apart
  below three members, so missing beats invented there (S-005's rule). A
  member must match `^[a-z0-9][a-z0-9_.+-]*$`; a capitalized token
  (lvm2's `Number`) or one holding whitespace (fuser's `-n SPACE`, inside
  a `[...]` group this rule never opens) stays part of the placeholder.
  Once choices are read from the placeholder itself, S-130's own rule
  applies and `value_name` is dropped rather than kept twice. Scoped to
  the option-table path (`emit_flags_with`); the usage-synopsis path is
  untouched. `must_attach_choices`/`must_not_value_name` state
  the claim.
- fleet: `alternation-value-is-choices` reads 0 labelled members in the
  seed-7 audit (`NOT EVALUABLE`, both self-check directions held, 8
  cases). Raw-shape count 26 tools/45 findings (angle/paren) and 44
  tools/62 findings (brace), 2026-09-12. Tree-level, full-`PATH` sweep:
  PLACEHOLDER_TREE_BEFORE tools before the fix, PLACEHOLDER_TREE_AFTER
  after. `sweep-diff`: PLACEHOLDER_FLAG_GAINS flag gains,
  PLACEHOLDER_FLAG_LOSSES flag losses, PLACEHOLDER_SUB_GAINS subcommand
  gains, PLACEHOLDER_SUB_LOSSES subcommand losses. Also moved `fzf`'s
  `--color=COLSPEC`'s `(dark|light|16|bw)` and cryptsetup's `token
  <add|remove|import|export>`, neither of them a target of the fix.

### S-156: a description tail that enumerates the values

- id: S-156
- looks like: |
      -O, --format=FORMAT        generate an image in FORMAT
                                 available formats: i386-coreboot, i386-multiboot,
                                 i386-pc, i386-xen_pvh, i386-pc-eltorito,
- tools: grub-mkimage, grub-mkstandalone, grub-install, mksquashfs, sqfstar, dpkg-deb
- handling: Fixed. A flag description whose tail is a labelled list
  (`available <word>:`, `allowed <word>:`, `possible values:`, `valid values:`,
  `one of:`) of comma-separated literal values becomes that flag's `choices`, with the
  label and list leaving the description. Gated hard: the label must be the
  last such label in the description, every member after it must match
  `^[a-z0-9][a-z0-9_.+-]*$` there must be at least three members (two after `allowed <word>:`, where
  a member may carry `(default)`, which becomes its text), the run
  must reach the end of the description (a final full stop is allowed), and
  the flag must have no choices yet. Fixture: `corpus/grub-mkimage/2.12`.
- fleet: 5 tools move on the PATH sweep subset, zero losses. 2026-10-05.

### S-157: a bare-word value placeholder after a single-dash-long spelling

- id: S-157
- looks like: |
      -Xstrategy strategy1,...,strategyN	compression strategy    mksquashfs
      -audit int             set audit trail level            Xvfb
- tools: ffplay, Xvfb, mksquashfs, sqfstar, ckbcomp, containerd-shim-runc-v2,
  docker-proxy, lshw, screen, sqlite3, xdpyinfo, xev, xkill, xlsatoms,
  ldattach, pod2usage, and the whole qemu-*-static family (42 tools)
- handling: Fixed, inside the single-dash-long table only (S-145's own
  gate: a document whose option rows are column-0 `-word` spellings with
  no `--long` row anywhere). `spaced_bare_word_value`
  (`mandible-extract/src/help_text/sections/repair.rs`) reads the one
  whitespace-delimited token after a table row's own single space as the
  value name, whatever its case, keeping a comma-separated run whole
  (`strategy1,...,strategyN`). Reading past that first token is refused:
  `qemu-arm64-static`'s own ragged three-column table
  (`Argument`/`Env-variable`/`Description`) separates `-dfilter`'s value
  from its `QEMU_DFILTER` column by only one more space, so a wider
  gap-based cut would swallow the next column into the value. The search
  is scoped to the row identified as the flag's own leading token, never
  any later occurrence of the same text in another row's description
  (`dbiprof`'s `-case_sensitive  for -match and -exclude` mentions
  `-match` in prose and must not donate it a fabricated value). The
  table gate is the whole safety argument. With the mirrored `--help`
  row of S-145 no longer counted against the gate, a two-word lowercase
  placeholder closed by a real column gap is one value (`gap_cut_two_word_value`,
  `-window_title window title`, `-loop loop count`, `-left x pos`), while an
  uppercase second word stays the next column (`range[,...] QEMU_DFILTER`);
  and a repeated spelling reads only the rows carrying the flag's own
  description (`-loop` in the player table vs in AVOptions). Fixture
  `corpus/ffplay/6.1.1-3ubuntu5-values`. `gcc`, `clang` and the `ld`
  family all carry `-DMACRO` glued values beside a real `--help` row, so
  their own tables never qualify.
- fleet: `spaced-bare-word-table-value`
  (`xtask/src/detector/spaced_bare_word_table_value.rs`) reads 9
  tools/12 findings on a full-`PATH` sweep of 2269 tools, 2026-09-12,
  each a table row the per-document evidence floor still refuses (a
  glued repeated-character shape, or a run the S-145 table gate itself
  excludes) — a documented lower bound, not a further fix.
  No labelled member of this family exists in any audit seed; the four
  self-checks are the only standing evidence. The fix itself moved 57
  tools with 0 flag-count and 0 subcommand-count losses on the same
  sweep-diff: `Xvfb`, `mksquashfs` and `sqfstar` gain their own named
  rows; the qemu family (42 tools) recovers `-cpu`'s and `-dfilter`'s
  value names; `lshw`, `ckbcomp`, `screen`, `sqlite3`, `xdpyinfo`,
  `xev`, `xkill`, `xlsatoms`, `ldattach`, `pod2usage`,
  `containerd-shim-runc-v2` and `docker-proxy` each recover at least
  one. The mirrored-`--help` gate moved `ffplay` and `ffmpeg` (two-word placeholders and
  the mirrored-`--help` gate), 0 losses on a full-`PATH` sweep of 2270
  tools, 2026-10-03. `git`, `gcc`, `aarch64-linux-gnu-g++-13`, `ar`, `pnpm`,
  `systemctl`, `tar`, `find`, `docker`, `clang`, `vim.basic` and
  `sg_map` stay byte-identical.

### S-158: a bracket group glued to an angle placeholder keeps only the group

- id: S-158
- looks like: |
      -L [<KIND>=]<PATH>  Add a directory to the library search path.
          --emit <TYPE>[=<FILE>]
- tools: rustc, dpkg, dpkg-statoverride, java, jlink, jdeps, jpackage,
  gp-collect-app, lto-dump, lto-dump-13
- handling: Fixed in `try_value`
  (`mandible-extract/src/help_text/grammar.rs`). Extends the S-097
  ruling ("a value spec written as two or more glued optional groups
  renders as its own source spelling") to a run that mixes a bracket
  group and a required angle placeholder: the whole glued run is the
  value name, source spelling kept, and the value becomes required once
  the required half joins it. Two symmetric additions: the bracket
  branch glues one adjacent angle group onto its own close
  (`take_glued_angle_group`, `-L [<KIND>=]<PATH>`); the bare-token
  branch glues one adjacent bracket group onto a captured angle
  placeholder (`take_glued_bracket_group`, `--emit <TYPE>[=<FILE>]`,
  `dpkg`'s `--force-<thing>[,...]`). A single, never-folded bracket
  group is normally left bracket-free for the renderer to wrap, so the
  bracket branch re-wraps it explicitly once a required angle group
  joins, or the source spelling would read `<KIND>=<PATH>` with the
  bracket gone.
- fleet: `glued-bracket-angle-run`
  (`xtask/src/detector/glued_bracket_angle_run.rs`) reads a raw-shape
  count of 1 tool (rustc) fleet-wide before this fix, maintainer-named
  (seed 7). Below the five-tool bar, shipped anyway as a gated exception
  (docs/design.md §16) because the same sweep-diff that measures S-157
  covers it: 0 flag-count and 0 subcommand-count losses across 2269
  tools, 2026-09-12. The fix moved 11 tools: `rustc`'s `-L`, `--emit`
  and `-C`/`--codegen`; `dpkg` and `dpkg-statoverride`'s
  `--force-<thing>[,...]` family; `java`, `jlink`, `jdeps`, `jpackage`
  and `gp-collect-app`'s `--add-modules <name>[,<name>...]` shape;
  `lto-dump`/`lto-dump-13`'s `-D`. No labelled member of this family
  exists in any audit seed; the four self-checks are the only standing
  evidence. `gcc`, `clang`, `aarch64-linux-gnu-g++-13` and the whole
  nine-control set stay byte-identical.

### S-159: a long spelling's own value name repeats into its description

- id: S-159
- looks like: |
           -s foo, --src-dir  foo  Set the src dir (historical md5sums live here)
           -d [n], --debug  [n]    Set the Debug level to N
- tools: lcf
- handling: Open, nothing built. The value name is written twice, once after
  the short spelling and once after the long one, and the second copy is
  read as the first word of the description, so `mandible lcf` shows
  `-s, --src-dir foo` described "foo Set the src dir ...". The reserved id is
  recorded here rather than dropped, because the shape is real and one tool
  is evidence enough to name it; what is missing is a second tool. Nothing in
  the seed-7 evidence separates this from a description that genuinely opens
  with the value's own name, which is why no rule was written.
- fleet: not measured. No detector was built, so there is no number, and the
  neighbouring shape a detector DOES count is the multi-word metavar of S-148
  (`pkcheck`'s `--details=KEY VALUE`, 1 tool/1 finding), which is a different
  defect on a different row shape.

### S-160: a value spec swallows the alias run's own trailing comma

- id: S-160
- looks like: |
        -w, --width=width, -width
        -p PCT,..., --pcts PCT,...
        -s, --sections=LIST, --section=LIST
- tools: pod2text, biolatpcts-bpfcc, make, tar, pr, systemd-run
- handling: Fixed for the case the grammar can already admit, refused for the
  rest, and the refusal is the interesting half.
  `recover_comma_swallowed_alias` (`mandible-extract/src/help_text/
  grammar.rs`) notices a value that ends in a literal `,` with a real
  spelling behind it — a genuine value never ends in a comma on its own —
  strips the comma and reads the alias run on. On a full-`PATH` sweep it
  fires on exactly one tool, `biolatpcts-bpfcc`, whose `-p PCT,...,
  --pcts PCT,...` row now reaches the tree as one entity spelled
  `-p, --pcts` where it was a lone `-p` before.
  It does NOT fix `pod2text`, which is the shape seed 7 named. The recovered
  spelling there is `-width`, a single-dash-long name, and `alias_follows`
  refuses it: `try_long` needs a `--` and `try_short` reads `-w` and chokes
  on the tail. Admitting a single-dash-long spelling needs S-145's own
  table test (no `--long` row anywhere in the document), and `pod2text`'s
  table is full of `--long` rows, so the same evidence that protects `gcc`,
  `clang` and `ld` from S-145 refuses `pod2text` here. That is the same gate
  that refuses `fuser`'s `-SIGNAL`. Reconsidered later and left refused.
  `pod2text`'s own usage line (`[--stderr] [-w width] [input [output
  ...]]`) spells `-w`, not `-width`, so S-172's own route (independent
  usage-line attestation of the exact reconstructed single-dash-long
  spelling) finds no evidence here either. Raw-shape count stays 1 tool,
  pod2text.
- fleet: `comma-swallowed-alias`
  (`xtask/src/detector/comma_swallowed_alias.rs`) reads 10 tools/31 findings
  post-fix on a full-`PATH` sweep of 2323 tools, 2026-09-13, which is the
  refused remainder. Reported, not gated. One flag gained fleet-wide, zero
  lost, zero subcommand movement, all nine named controls byte-identical.

### S-161: a `/`-joined second spelling outside a lowdown bullet

- id: S-161
- looks like: |
          -W / --warn [LINT]       Set lint warnings
          -A / --allow [LINT]      Set lint allowed
- tools: cargo-clippy
- handling: Fixed. S-144 taught `join_slash_alias`
  (`mandible-extract/src/help_text/sections/bullets.rs`) to rewrite a spaced
  `/` between two flag-shaped tokens into the ordinary comma-joined alias
  `parse_flag_spec` already reads, and a later change ungated it from the lowdown
  bullet marker (the separator must be exactly `/` with one space each
  side, and what follows must itself be flag-shaped, so a path or the word
  "input/output" in a description is never touched). `emit_flags_with`
  calls it on any option-table row. It still missed `cargo-clippy` because
  the row text arrives indented and the repair read the empty text before
  the first space as the spelling; it now skips the indent. `-W` carries
  `--warn` and the value `[LINT]`, and likewise `-A`, `-D`, `-F`.
  `corpus/cargo-clippy/0.1.97` pins it.
- fleet: `slash-joined-alias-outside-bullet`
  (`xtask/src/detector/slash_joined_alias_outside_bullet.rs`) reads 1 tool/4
  findings on a full-`PATH` sweep of 2323 tools, 2026-09-13, unchanged by the
  widening, and far below the five-tool bar. Reported, not gated. The
  widening itself moved no flag anywhere in the fleet: zero gains, zero
  losses, no `spellings changed` row in the sweep-diff.

### S-162: a leading diagnostic line inside the chosen document

- id: S-162
- looks like: |
      /usr/bin/fuser: Invalid option --help
      Usage: fuser [-fIMuvw] [-a|-s] [-4|-6] [-c|-m|-n SPACE]
- tools: fuser, Xvfb, nfsidmap
- handling: Fixed (the diagnostic-drop half). A tool that refuses `--help` often
  prints one option-rejection line first, then its document anyway. The
  chosen stream's own first non-empty line is dropped before any layout
  analysis when it names an option-rejection (`invalid`/`unrecognized`/
  `unknown`/`illegal option`, case-insensitive), optionally preceded by the
  program's own name or path and `": "`. No later line is ever dropped this
  way. A `<program>: ` prefix glued in front of a usage label
  (`nfsidmap: Usage: ...`) is stripped the same way, wherever it sits, not
  only on the first line. Same hazard class as S-029 and S-091: a diagnostic
  preamble merged into the document is how banner text becomes fabricated
  structure.
- fleet: `leading-diagnostic-line` (`xtask/src/detector/leading_diagnostic_line.rs`)
  is family `None`: no DEFECT_FAMILIES label covers this shape, so its
  calibration reads NOT EVALUABLE rather than a score. Self-checks hold
  (5/5). Raw-shape grep count: 197 tools / 198 findings for the leading
  diagnostic over both streams; the detector reads the tree's chosen stream
  only, and that count is an upper bound, not this family's own fleet
  count. 2026-09-12.

### S-163: `+word`, `+/-name` and `[+-]name` option rows

- id: S-163
- looks like: |
      +bs                    enable any backing store support
      -bs                    disable any backing store support
      +/-render		   turn on/off RENDER extension support(default on)
      [+-]accessx [ timeout [ ttb [ tpo [ ctrls ]]]] enable/disable accessx
- tools: Xvfb, fzf, lsof
- handling: Fixed. Three rules. (1) A `+word` row — a letter-led run after
  the sigil (`+bs`, `+byteswappedclients`) — is admitted beside a
  flag-shaped neighbor (`has_flag_shaped_plus_neighbor`), the same evidence
  bare `+`/`+<placeholder>` already required (S-095), extended to a whole
  word. That neighbor check no longer requires the neighbor row itself to
  carry leading whitespace: a headingless table (S-165) sits flush at
  column 0, and `+bs`'s own neighbor `-bs` does too. The gate this rides on
  (`scan_flags_block`'s own "indented, or already inside an open block"
  test) is widened the same way, so a `+word` row is admitted at column 0
  once a real entry has already opened the block. (2) `+/-word`, `-/+word`,
  `[+-]word` and `[-+]word` each expand to two entities, `+word` and
  `-word`, sharing the row's own description and any trailing value spec
  verbatim. (3) Neither rule fires where the sigil is not the row's own
  leading token: `xxd`'s `-s [+][-]seek` opens with `-s`, and stays
  refused, matching S-097's own counter-case.
  Three further defects on this same shape are fixed, all in
  `help_text::sections::repair.rs`/`flag_rows.rs`. (4) An alternation
  row's own expansion never duplicates or overwrites a spelling an
  ordinary row elsewhere in the document already documents:
  `+/-render`'s own `-render` half used to collide with the standalone
  `-render [default|mono|gray|color]` row, and the collision cost the
  ordinary row its own value and description
  (`resolve_alternation_spelling_collisions`, run last, after every
  other repair, so richness — an already-recovered value or choices —
  decides which duplicate survives). (5) `+word` and its `-word` sibling
  read the same value column: `parse_plus_sigil_spec`'s hand-rolled word
  scan already reads a bare, unbracketed value correctly (`+extension
  name`'s `name`), but the ordinary `-word` row goes through
  `repair_single_dash_long_options` instead, which only recovers a
  bracket/angle or `=`-glued value and silently drops a bare one — the
  already-correct value is now borrowed onto the sibling
  (`borrow_plus_word_value_for_dash_sibling`) rather than teaching the
  ordinary repair to guess at bare words (still out of scope, S-117's own
  reasoning). (6) A `+word` spelling longer than one character renders in
  the wrong column: `mandible-tui`'s own column-choice test treated every
  dashless spelling alike, so `+render`/`+extension` landed in the short
  column at column 0 instead of beside `-render` in the long column; a
  one-character dashless spelling (`+i`, `fzf`'s own row) still belongs in
  the short column, and a modifier letter or environment variable name
  (dashless for an unrelated reason) stays there regardless of length
  (`mandible-tui/src/render/detail_pane/layout.rs::bare_spelling_column`,
  spec §9.1a). The same distinction fixed the render *gap*:
  `spelling_is_sigil` used to glue any dashless spelling's value with no
  space (the argfile sigil's own `@<file>` shape), which rendered
  `+extension name` as `+extensionname`; now only a spelling that is
  nothing but its own bare sigil character (`@`, the standalone `+`)
  glues, never a `+word` that already carries its own word
  (`mandible-tui/src/render/detail_pane/entity.rs::spelling_is_sigil`).
- fleet: `plus-word-option` (`xtask/src/detector/plus_word_option.rs`, rule 1)
  and `plus-minus-alternation-option`
  (`xtask/src/detector/plus_minus_alternation_option.rs`, rules 2/3) are
  both family `None`, so calibration against the seed-7 labelled set reads
  NOT EVALUABLE for each. Self-checks hold (7/7 and 7/7). Raw-shape count:
  3 tools / 7 findings for `+word` (Xvfb, fzf, lsof), 1 tool / 2 findings
  for `+/-name` (Xvfb); both are upper bounds, not the tree-level count.
  Full-`PATH` sweep-diff of 2269 tools against `origin/main` 0b30c15,
  2026-09-12: 0 flags lost anywhere, 11 flags gained across 2 tools —
  Xvfb 69 to 78 (+bs, +byteswappedclients, +iglx, +xinerama, +extension,
  +render, +accessx, -accessx), fzf 63 to 65 (+i, `+s, --no-sort`). Every
  gain checked against the tool's own `--help` text.

### S-164: the root description reused as a flag group's own label

- id: S-164
- looks like: |
      usage: fc-scan [-bcVh] ... font-file...
      Scan font files and directories, and print resulting pattern(s)

        -b, --brief            display font pattern briefly
- tools: fc-scan, fc-validate, grub-macbless, lto-dump, Xvfb
- handling: Fixed. A sentence directly above a flags block, with no
  recognized heading word, is read two ways at once: once as the node's
  own root `description` (the leading-prose rule), and a second time as
  that block's own group label (`set_pending_bare_label`'s flush-heading
  shortcut, S-146, and the "recognized heading" flags-block path's
  `meaningful_flag_group` fallback). A label equal, verbatim (trimmed), to
  the root description is now refused at both sites: a sentence already
  spent as the description is not available a second time as a group.
  `gcc-ranlib-13`'s own `The options are` label is unaffected, since its
  text differs from the description.
- fleet: `description-reused-as-group-label`
  (`xtask/src/detector/description_reused_as_group_label.rs`) is family
  `None`, so calibration reads NOT EVALUABLE. Self-checks hold (4/4).
  `fc-scan` and `grub-macbless` are the maintainer-named specimens;
  `fc-validate` and `lto-dump` are pre-existing, previously-`ok` corpus
  fixtures the fix also silently repaired (both re-blessed, group lines
  removed, nothing else changed). Full-`PATH` sweep-diff of 2269 tools
  against `origin/main` 0b30c15, 2026-09-12: 0 flag/subcommand losses. The
  detector itself still reads 2 tools / 2 findings fleet-wide after this
  fix (`"where possible options include:"`, `"where options include:"`),
  a different pair of tools; left as a
  future finding, not chased here.

### S-165: a headingless table lands in the root description

- id: S-165
- looks like: |
      Unrecognized option: --help
      use: X [:<display>] [option]
      -a #                   default pointer acceleration (factor)
      -ac                    disable access control restrictions
- tools: Xvfb, memhog
- handling: Fixed. `extract_description`'s own bound
  (`leading_prose_bound`) is a blank-line search with no notion of a
  flags block at all; with no blank line anywhere in the document, it
  returns the whole document, so a headingless table's rows land in the
  description as well as being independently recovered by `scan_entries`.
  Narrowly bounded: only when no blank line exists at all does the
  description scan now also stop at the first line
  `starts_attested_headingless_flag_block` (S-052's own recognizer)
  accepts as a real option row, so an ordinary document's already-correct,
  cheap bound pays nothing extra. Xvfb's own `use: X [:<display>]
  [option]` line, an unusual `use:` label rather than `usage:`, is the
  root cause `flags_block_start` never reaches on its own. `memhog`
  showed the bound was still too narrow: its first line IS a
  recognized usage line (an unlabelled synopsis opening on its own name),
  so the original gate (also requiring no usage line recognized) never
  fired, and the flag rows after that one usage line still landed in the
  description the same way. The `no usage line recognized` half of the
  gate is dropped; `no blank line anywhere` is the only precondition left,
  since that alone already keeps the bound cheap for an ordinary document.
  This is the same specimen S-164 fixes the group-duplication half of;
  landing this fix first is what let S-163's `+word` and alternation rows
  reach column 0 at all.
- fleet: `headingless-table-in-root-description`
  (`xtask/src/detector/headingless_table_in_root_description.rs`) is
  family `None`, so calibration reads NOT EVALUABLE. Self-checks hold
  (4/4). Two tools, below the five-tool bar, maintainer-named (Xvfb;
  memhog, which the maintainer audited: "yeah this one needs full
  revision"). Full-`PATH` sweep-diff of 2269
  tools against `origin/main` 0b30c15, 2026-09-12: 0 flag/subcommand
  losses anywhere. The detector's own word-boundary heuristic still reads
  30 tools fleet-wide after this fix — a broader symptom (a description
  repeating several of its own tree's flag spellings) than the narrow
  structural cause this fix closes (no blank line anywhere); left as a
  future finding, not chased here. The widening (dropping the
  usage-line precondition) was not re-swept fleet-wide; reported, not
  gated on a fresh number.

### S-166: header-declared three-column option table, env-variable column

- id: S-166
- looks like: |
      Argument             Env-variable         Description
      -h                                        print this help
      -g port              QEMU_GDB             wait gdb connection to 'port'
      -cpu model           QEMU_CPU             select CPU (-cpu help for list)
- tools: the whole `qemu-*-static` fleet (one help template, 42 tools)
- handling: A header row whose cells name its own columns is read at the column
  offsets that header declares, stronger evidence than a heading. The middle
  column, named as an environment variable, becomes the matching flag's own
  `Entity::env_var` cross-reference (spec §4.5), never folded into the
  description. `-cpu` and `-dfilter` also lost their own value name outright;
  a header-declared table's own argument field is read directly rather than
  through the general single-dash-long repair, whose bare-word value recovery
  regressed `dbiprof`'s `-match=K=V` when tried document-wide. A fabricated
  `-E` row and group, folded in from the prose paragraph below the table,
  stop appearing once the table is read as ending at the header's own column
  structure, at the first blank line.
- fleet: `header-declared-env-column` reads 0 findings post-fix on
  `qemu-riscv64-static` and `qemu-arm64-static`; raw-shape grep over the
  seed's own captures reads 42 tools / 42 findings, the whole `qemu-*-static`
  set, 2026-09-12.

### S-167: a usage form's leading word carries a bracketed abbreviation suffix

- id: S-167
- looks like: |
      Usage:
        lldb-server v[ersion]
        lldb-server g[dbserver] [options]
        lldb-server p[latform] [options]
- tools: lldb-server, lldb-server-18, gcc-ar, unsquashfs, sqfscat, bridge
- handling: Fixed, revised. A usage form whose leading word
  after the program name is a command word with a bracketed
  optional-abbreviation suffix names a subcommand: the node is named by the
  whole word with the brackets removed (`gdbserver`), and that same whole
  word is the displayed name — the maintainer rejected showing the
  bracketed source spelling (`g[dbserver]`) in the tree. The row's own short
  prefix (`g`) is kept as an alias instead of a display spelling. The nodes
  are `invocation_attested`, never `heading_attested`, but now also carry a
  third, narrower attestation bit, `abbrev_probe_attested`, admitted only
  for a node this exact recognizer produced (design §6 rule 0). That bit
  alone now clears rule 0's probe gate, so `mandible lldb-server`'s three
  children are probed with their own full word (`lldb-server gdbserver
  --help`) and fill their own flags; rule 0's thirteen-program list still
  wins first and unconditionally, proved by the `exec_policy` shim suite.
  Confirmed directly: `lldb-server 'g[dbserver]' --help` also answers,
  byte-identical to `lldb-server gdbserver --help`, because lldb-server
  matches its subcommand by prefix — the bracketed form is not refused
  here, but the full word is still the right argv, since it is the word a
  user would type and the bracket characters have no business in argv.
  The emitted name is the source token minus its bracket characters and
  nothing else changed, which is why design §7 Tier B rule 7's existence
  oracle needed a narrow amendment (§16): `gdbserver` is not a contiguous
  substring of the raw text, only `g[dbserver]` is, so the oracle now also
  attests a subcommand name reached this way. Revised twice more. The
  probed child's own USAGE line used to gain a second, redundant copy of
  the node's name in front of text that already named both the tool and
  the subcommand (`gdbserver lldb-server g[dbserver] [options] ...`):
  `mandible-tui`'s `usage_form::word_names_node` now also recognizes a
  usage line's own bracket-abbreviated leading word as naming the node,
  through `mandible_core::reconstruct_abbrev_word` (moved there from
  `mandible-extract` so the renderer can reach it without a real
  dependency on that crate), so the existing S-108 substitution path
  replaces `g[dbserver]` with `gdbserver` in place instead of prepending.
  And the row's own short prefix, kept as `CommandNode::aliases` per the
  ruling above, rendered nowhere: the detail pane now prints an `alias:`
  line under the node's summary when `aliases` is non-empty.
- fleet: `usage-optional-word-table`
  (`xtask/src/usage_optional_word_table.rs`) named 10 tools/17 findings as a
  raw shape before the fix. What moved on a full-`PATH` sweep of 2323
  tools, 2026-09-13: 6 subcommands gained across 2 tools, `lldb-server`
  0 to 3 and `lldb-server-18` 0 to 3, with names `gdbserver`, `platform` and
  `version`. Zero flag losses, zero flag gains, zero subcommand losses, and
  all nine named controls byte-identical. The same-day display/alias/probe
  amendment above changed no node counts (names, not display forms, gate
  fleet-wide sweeps), so this count stands unchanged. Fixture:
  `corpus/lldb-server/18.1.3`, whose `must_display_name` pins all three
  repaired names; the fixture replays frozen bytes with no subprocess, so
  it cannot show the probe-filled children a live run produces.

### S-168: a colon-introduced choice list under a placeholder pair

- id: S-168
- looks like: |
      +extension name        Enable extension
      -extension name        Disable extension
       Only the following extensions can be run-time enabled/disabled:
      	Generic Event Extension
      	MIT-SHM
      	XTEST
- tools: Xvfb; raw-shape grep also finds `chmem`'s "Supported zones:"
  (`DMA`, `DMA32`, `Normal`, `Highmem`, `Movable`) under `-z, --zone <name>`
- handling: Fixed for Xvfb. A colon-terminated introducer sentence
  (`looks_like_choice_list_introducer`) directly followed by at least two
  bare-name item lines (`looks_like_choice_list_item` — a short run of
  hyphenated words, refused the moment a genuine column gap appears, which
  is what tells this apart from `as`'s own *described* sub-option rows,
  S-015's territory) becomes the placeholder's own `choices`
  (`mark_choice_list_rows`, `mandible-extract/src/help_text/sections/flag_rows.rs`).
  Neither the introducer line nor the items are folded into the row's own
  description. When the placeholder is shared by a `+word`/`-word` pair
  (S-163), the same choices reach both halves
  (`spec_word_after_sigil`'s pairing check), since the pair documents one
  value column twice. Two further repairs on the same specimen ride along:
  `+extension`/`-extension` used to read different value columns for the
  same `name` placeholder — the `+word` grammar (`parse_plus_sigil_spec`)
  already read a bare word correctly, and now that value is borrowed onto
  the `-word` sibling when the ordinary single-dash-long repair could not
  recover it on its own (`borrow_plus_word_value_for_dash_sibling`); and
  the `+/-render` alternation row's own expansion used to collide with the
  ordinary `-render` row, duplicating `-render` and losing its own
  four-choice bracket value — the expansion now contributes only the
  spelling an ordinary row does not already document
  (`resolve_alternation_spelling_collisions`), both in
  `mandible-extract/src/help_text/sections/repair.rs`. `-render`'s own
  bracket value was lost separately: `row_is_table_shaped` required a
  tab or double-space gap that a single-dash-long table with no column
  padding at all (S-165's own headingless shape) never has; a genuine
  `<...>`/`[...]` placeholder exactly one space after the name is now
  admitted as the same evidence. Fencing gap found on a break-it check:
  disabling `resolve_alternation_spelling_collisions` still passes
  `must_describe["-render"]` and `must_value_name["-render"]`, since a
  duplicate entity does not stop the first matching one carrying the
  right value — only `expected.snap`'s byte compare catches the
  duplicate today. A `must_not_duplicate_spelling` contract field would
  fence it directly; not added.
- fleet: `choice-list-under-placeholder`
  (`xtask/src/detector/choice_list_under_placeholder.rs`) is family `None`,
  so calibration reads NOT EVALUABLE; self-checks hold (4/4). The
  tree-level reach is **1 tool** — a full-`PATH` sweep of 2323 tools names
  `choices changed` on Xvfb and nothing else, 2026-09-13 — well short of
  the five-tool bar; this ships on the gated-exception route (docs/design.md §16:
  maintainer-audited, fixture promoted out of `[xfail]`, zero-loss sweep,
  controls byte-identical), not because the rule cleared it. Raw-shape
  grep over `audit/queue-captures/`: 26
  tools / 26 findings, an upper bound on the raw shape alone. The other 25
  (`bash`, `perf`, `usbip`, `dmesg`, `bpftool`, and others) are unaudited
  and this rule does not reach them — nothing was fabricated on a tool
  nobody read. `Xvfb` is the one fixture fixed and corpus-pinned here
  (2026-09-13).

### S-169: a command table inside the usage block

- id: S-169
- looks like: |
      Usage:

      dmsetup
              [--version] [-h|--help [-c|-C|--columns]]
              [-v|--verbose [-v|--verbose ...]] [-f|--force]
              ...

      	help [-c|-C|--columns]
      	create <dev_name>
      	    [-j|--major <major> -m|--minor <minor>]
      	    ...
      	remove [--deferred] [-f|--force] [--retry] <device>...
      	ls [--target <target_type>] [--exec <command>] [--tree]
      	...
- tools: dmsetup, dmstats; a fleet-wide raw-shape grep over
  `audit/queue-captures` also named claude, cryptsetup,
  dpkg-maintscript-helper, ethtool, fail2ban-client, ffplay, fwupdmgr,
  fwupdtool, integritysetup, kernel-install, modprobe,
  update-xmlcatalog, veritysetup (15 tools, a loose upper bound, not a
  calibrated count)
- handling: Fixed. A bare `Usage:` label (nothing else on its line)
  followed by a blank line and the tool's own name alone on its line,
  heading its root invocation form, is now recognized as continuing the
  *same* labelled usage block (`scan_usage_section`'s own
  `bare_usage_label_only` gate, reusing the unlabelled-synopsis
  continuation machinery via the new
  `looks_like_bare_name_then_usage_fragment` predicate — the existing
  `looks_like_stanza_continuation_head` requires a *single* self-closed
  docopt bracket row on the next line, which a line carrying several
  bracket groups at once is not). Before this, the block ended at that
  first blank line, and the root's own flags plus the whole command
  table fell through to the generic body scanner, which read the
  tab-indented command lines as fabricated group labels
  (`Create <dev_name>`). Once the root stanza is recovered this way
  (`UsageScan::recovered_bare_root_stanza`), the very next block is
  tried against `scan_headingless_usage_command_table`
  (`help_text/sections/usage_command_table.rs`): one row per command,
  never repeating the tool's own name (S-016's own shape, a table whose
  rows *do* repeat it, is distinct and takes priority), each row's own
  flags/operands recovered from its own line and any deeper-indented
  continuation via the existing `extract_usage_flags`/
  `extract_positionals`. A repeated command word (`create <dev_name>` /
  `create --concise ...`) folds into one node, its second invocation
  form's flags merged in. Every emitted node is `invocation_attested:
  true`, `heading_attested: false` — a usage block is not a heading, so
  spec §6 rule 0's second gate keeps declining to probe these words,
  proven by the corpus fixtures' snapshots carrying no
  `heading_attested` field at all. Gated on `recovered_bare_root_stanza`
  specifically, not merely "a labelled usage block existed somewhere":
  an ordinary `Usage: prog [opts]` tool whose body happens to start at
  the same indent as a real table (`ar`'s modifier tables) must never be
  mistaken for this shape, caught by a regression this fix's own
  break-it check reproduced and fixed before shipping. Every row of a
  command is that command's own invocation form, so a self-closed
  bracket group (`[--force]`) no longer consumes the operand behind it:
  `remove [--deferred] [-f|--force] [--retry] <device>...` keeps
  `device...`, `rename <device> [--setuuid] <new_name_or_uuid>` keeps
  both operands (dmsetup 33 -> 38 operands, dmstats `create --filemap`
  gains `file_path`). Still open: `-n|--notable|--table {<table>|<table_file>}`
  reads as one flag (an alias run followed by a value does not say which
  spelling takes it) and `stats <command> [<options>]` has no `options`
  operand, since `options` is the generic placeholder word.
- fleet: `usage-command-table`
  (`xtask/src/detector/usage_command_table.rs`), self-checks held both
  directions (fires on the pre-fix shape, silent once every row is a
  real subcommand); no seed-labelled tool carries this shape, so
  `Detector::family` returns `None`. A calibrated fleet-wide count
  needs a full-`PATH` sweep, not run as part of this fix.

### S-170: a bracket group of flags is not a value

- id: S-170
- looks like: |
      [-h|--help [-c|-C|--columns]]
      [-v|--verbose [-v|--verbose ...]]
- tools: dmsetup; a fleet-wide raw-shape grep over `audit/queue-captures`
  named 186 tools, certainly over-matching (any bracketed alternation
  glued to another bracket, most of them real values) — not a calibrated
  count
- handling: Fixed. `help_text::grammar::try_value`'s bracketed-value arm
  now refuses to fold a `[VALUE]` group into a value at all when
  `VALUE`'s own `|`-separated members are entirely option spellings
  (`-c`, `-C`, `--columns`) or a bare ellipsis word — `try_value` returns
  `None` for that case, so the flag carries no value and nothing is
  invented in its place, exactly as an unrecognized value spec already
  does elsewhere in this function. Requires a genuine `|` alternation:
  a lone dash-led word inside one bracket with no alternation at all
  (nvim's own `--remote[-subcommand]`) is a real, if oddly spelled,
  value placeholder and must keep it — caught by this fix's own
  regression run against the existing corpus before shipping (`nvim`
  briefly lost `--remote`'s value during development) and now asserted
  by `bracket_group_is_pure_flag_alternation`'s own `content.contains('|')`
  gate. One shared engine, so every framework gets the fix at once (spec
  §7 Tier B rule 1).
- fleet: `nested-flag-group-as-value`
  (`xtask/src/detector/nested_flag_group_as_value.rs`), self-checks held
  both directions; no seed-labelled tool carries this shape, so
  `Detector::family` returns `None`. A calibrated fleet-wide count needs
  a full-`PATH` sweep, not run as part of this fix.

### S-171: a numbered `X1 X2 ...` pair sits ahead of a later required operand

- id: S-171
- looks like: |
      SYNTAX: mksquashfs source1 source2 ...  FILESYSTEM [OPTIONS] [-e list of
      exclude dirs/files]
- tools: mksquashfs
- handling: Fixed. S-136's sibling: `mksquashfs`'s own numbered pair is
  unbracketed, like `genccode`'s `filename1 filename2 ...`, but it is not the
  line's own tail — `FILESYSTEM` follows it — so S-136's own collapse
  (`collapse_numbered_variadic_tail`, called only from
  `recover_primary_tail_operands`) never runs: that function is itself gated
  on `extract_positionals`'s per-line ALL-CAPS loop finding nothing at all,
  and here that loop already reads `FILESYSTEM`. A new, independent function,
  `recover_leading_numbered_pair` (`mandible-extract/src/help_text/sections/
  multiword.rs`), runs unconditionally rather than only on an empty `out`,
  requires a further operand-shaped group after the pair (a pair with
  nothing behind it is S-136's own shape), and only ever adds at the front —
  never replaces — so a tool the loop above already read this pair some
  other way is untouched. `corpus/mksquashfs/4.6.1` gains the `source`
  positional; `genccode`'s own pair sits at the true tail (nothing follows)
  and is declined here by design, staying on S-136's own path unchanged.
  `linux-version`'s raw text has the same shared-stem-plus-integer shape
  (`sort [--reverse] [VERSION1 VERSION2 ...]`) but its defect is unrelated:
  that whole invocation form is a non-primary usage line, and
  `extract_positionals` only ever reads positionals off the primary one
  (S-004) — no numbered-pair rule reaches a line `extract_positionals`
  never visits. Declined here; a fix would mean recovering positionals from
  every alternate form, a materially larger, riskier change out of this
  item's scope.
- fleet: not swept fleet-wide (2 tools/2 findings on the maintainer's own
  raw grep, both read above); below the five-tool floor. Shipped as a
  gated exception (docs/design.md §16): `corpus/mksquashfs/4.6.1` gains the
  assertion and stays passing, the corpus sweep (164 fixtures) shows this
  fixture as the only change, and all nine named controls stay
  byte-identical (see gate log). `sqfstar` was checked and is not a member:
  its own usage has no numbered pair at all.

### S-172: a usage-line single-dash-long token split after one letter

- id: S-172
- looks like: |
      usage: /usr/bin/lshw [-format] [-options ...]
      Usage: fuser ... [-k [-i] [-SIGNAL]] NAME...
- tools: lshw, fuser, cgi-fcgi, jarsigner
- handling: A single-dash-long spelling that stands alone as its own bracketed
  token in a usage line — never joined to a separate value by a space, an
  `=`, or a bracket of its own — reached the tree split into a short flag
  plus a swallowed value (`-format` to `-f` valued `"ormat"`, `-SIGNAL` to
  `-S` valued `"IGNAL"`). Two sites, one shape: a usage-derived flag's own
  swallowed tail is repaired when uniformly lowercase and the reconstructed
  name matches a `<word> can be` heading the same document carries
  (`recover_can_be_placeholder_flags`, also recovering `-options`, dropped
  entirely as the generic option-list placeholder before this); a
  table-derived flag's swallowed tail is repaired when the tool's own
  usage line independently spells the same name as one stand-alone
  bracketed token (`repair_usage_attested_single_dash_long`) — direct proof
  from a document location distinct from the row itself, never a loosening
  of S-145's own table-wide gate, which stays closed for both tools (no
  unambiguous single-dash-only row establishes either document as that
  convention). Never claims a bundle of already-known short flags
  (`rpcbind`'s own `-adhilswfr`, left to the bundling family).

  Refused when the case changes at the split point — a lowercase flag
  letter running straight into an uppercase tail — because that is the
  GCC/Clang glued-value convention, not a longer name. `memhog`'s usage
  line brackets `[-rNUM]` exactly the way `fuser`'s brackets `[-SIGNAL]`,
  and `-r` valued `NUM` is the correct parse, so without this guard the
  repair destroyed a real value name. `fuser`'s `-SIGNAL` is uppercase
  throughout and so has no such transition; `lshw`'s `-format` is
  lowercase throughout. Found by the full-`PATH` sweep and by nothing
  else: memhog's flag count is 3 either way, so the change lands in the
  sweep-diff's field-level list and never on the loss bar, and neither
  fixture tool carries the shape. Fenced by
  `memhogs_glued_uppercase_placeholder_is_never_usage_attested`
  (`sections/repair.rs`), memhog having no fixture of its own; that
  test's doc comment states the one label it adds to memhog's text and
  why a bare `parse` needs it.

  A usage-derived flag is admitted by a different evidence source, since
  its own usage line cannot attest itself: the whole word (`-connect`,
  `-start`, `-bind`; `-verify`) stands alone on two or more distinct
  document lines, lowercase throughout, with a tail of three or more
  characters. A short flag with a glued value is not also written as a
  separate token on a second line. The value is the `<placeholder>` that
  follows the word in every usage occurrence, else none
  (`usage_word_flags.rs`). Fixture: `corpus/cgi-fcgi/2.4.2-connect`.
- fleet: `usage-attested-single-dash-long`
  (`xtask/src/detector/usage_attested_single_dash_long.rs`) measures against
  the parse (a swallowed-value split whose name a usage line independently
  attests), not the raw text alone. Both fixture tools, lshw and fuser, are
  seed-7 maintainer-audited (`audit/7.toml`'s own `k1 = true` rows); no
  broader full-`PATH` sweep was drawn, so the honest count is 2,
  below the five-tool bar. Shipped as a gated exception (docs/design.md
  §16): both fixtures promote out of a prior unfixed state, `cargo xtask
  corpus` is zero-loss, and every self-check holds, both directions.

### S-173: a description's own `* NAME - VALUE` bullet split at its inline dash

- id: S-173
- looks like: |
      Each TYPE has the default FILE name:
      * asm - CRATE_NAME.s
      * llvm-bc - CRATE_NAME.bc
- tools: rustc
- handling: Fixed (TUI render layer, not the parser: the description
  field itself was already whole — `mandible-extract` joins these lines
  correctly). `wrap_description`'s enumerator-break heuristic
  (`mandible-tui/src/render/detail_pane/wrap.rs`) treats a bare `-` word as
  opening a fresh enumerated item unconditionally, so the ` - ` inside each
  bullet's own `* asm - CRATE_NAME.s` opened a second, spurious break,
  splitting `* asm` from `- CRATE_NAME.s`. `opens_enumerated_item` now
  refuses a bare `-` sitting two words after a bare `*` opener — that dash
  is the bullet's own inline separator, not a new item. These are prose
  bullets, never choices; nothing about `Entity::choices` changes.
- fleet: A broadened raw-text sweep of the frozen `audit/queue-captures` set
  (2301 tools) for a description line opening `[*+-]` or a digit bullet
  followed by ` - ` inside its own text finds this shape on 1 tool, rustc,
  9 findings (`* asm`, `* llvm-bc`, `* dep-info`, `* link`, `* llvm-ir`,
  `* metadata`, `* mir`, `* obj`, `* thin-link-bitcode`); `-`/`+`/digit-led
  variants add 0 tools. Below the five-tool bar; shipped anyway as a small,
  self-contained render-layer generalization with its own unit tests
  (`mandible-tui/src/render/detail_pane/wrap.rs`'s `tests` module), verified
  not to disturb the genuine `N ->` (`sg_luns`) or real dash-bullet
  (`fail2ban-client`) shapes the same heuristic serves.

  Both the defect and the fix live entirely in `mandible-tui`'s render
  layer, not in `mandible-extract`'s parser: the description field a
  fixture snapshots is already whole (`xtask corpus --show` confirms this
  directly). A full-`PATH` sweep, which measures the extracted tree, is
  structurally blind to this family — a sweep-diff can show zero change
  here and that is expected, not evidence of nothing shipped. The named
  controls (screen-level, post-render output) and the unit tests above are
  this family's actual regression fence, not a sweep.

### S-174: a value spec's nested bracket pair with trailing text before the outer close

- id: S-174
- looks like: |
      --listen[=[ADDR:]PORT]
      -l [<KIND>[:<MODIFIERS>]=]<NAME>[:<RENAME>]
- tools: cpio, fzf, journalctl, lsusb, node, nodejs, rustc
- handling: Fixed, CLEARS THE FIVE-TOOL BAR, generalizing S-119.
  S-119's own bracket matcher requires the outer group to close immediately
  after the inner pair's own close; each tool above carries more of the
  outer group *after* the inner pair closes before the true outer close, so
  S-119's matcher refused them and the naive first-`]` reader truncated the
  value. `nested_bracket_content_general`
  (`mandible-extract/src/help_text/grammar.rs`) matches by bracket depth
  instead of anchoring to the inner close, still refusing a second nested
  pair or a second level of nesting — the same exclusions S-119 documents
  (`fzf-tmux`'s `[WIDTH[%][,HEIGHT[%]]]` stays out of scope). Distinct id
  from S-158, which records the same first-nesting-level defect S-119
  already fixed; S-158's entry folds into S-119/S-174 rather than keeping
  three ids for two defects.

  Not a complete recovery everywhere — only the outer bracket group is
  recovered, so a spec with real content *after* that group's own close
  still loses that trailing part. Per tool: `node`/`nodejs` (`--inspect`,
  `--inspect-brk`, `--inspect-wait`) and `journalctl` (`-n`/`--lines`) and
  `fzf` (`--listen`) come out COMPLETE, nothing left over after the outer
  group. `cpio` (`-I`/`-O`) keeps `FILE-NAME` unrendered after
  `[[USER@]HOST:]`; `lsusb` (`-s`) keeps `[devnum]` after `[[bus]:]`; `rustc`
  (`-l`) keeps `<NAME>[:<RENAME>]` after `[<KIND>[:<MODIFIERS>]=]`. Fixing
  the trailing part too is a further, separate rule.

  That further rule, `glued_bracket_group_residue`
  (`mandible-extract/src/help_text/grammar.rs`), fixes all three. It
  glues whatever sits directly on the outer close with no separator: a
  required angle placeholder, itself optionally followed by one more
  glued bracket group (`rustc`'s `<NAME>[:<RENAME>]`, value becomes
  Required); a bare further bracket group (`lsusb`'s `[devnum]`); or an
  ALL-CAPS-only glued word (`cpio`'s `FILE-NAME`), gated to carry no
  lowercase letter so a description that happened to start immediately
  after the bracket is never mistaken for a fourth glued group. Raw-shape
  count for the residue alone: the three tools this entry already named;
  no wider grep was run beyond the tools already on record
  here.
- fleet: `nested-bracket-value-general` (the depth-tracked matcher itself; no
  separate xtask detector module) moved 7 tools on a full-`PATH`
  sweep of 2323 tools, zero losses, 2026-09-13: `cpio` `-I`/`-O` (`[USER@` -> `[[USER@]HOST:]`,
  raw `-I [[USER@]HOST:]FILE-NAME`), `fzf` `--listen` (`[[ADDR:]` ->
  `[[ADDR:]PORT]`), `journalctl` `-n`/`--lines` (`[+` -> `[[+]INTEGER]`),
  `lsusb` `-s` (`[bus` -> `[[bus]:]`, raw `-s [[bus]:][devnum]`), `node` and
  `nodejs` `--inspect`/`--inspect-brk`/`--inspect-wait` (`[host:` ->
  `[[host:]port]`, raw `--inspect[=[host:]port]`), `rustc` `-l`
  (`<KIND>[:<MODIFIERS>` -> `[<KIND>[:<MODIFIERS>]=]`). Clears the
  five-tool admission bar; not a gated exception. `corpus/fzf/0.44.1`'s own
  `must_value_name["--listen"]` assertion passes (`[[ADDR:]PORT]`), a
  corpus run over all 155 fixtures is zero-loss (0 failed), and the nine
  named controls (`git`, `gcc`, `aarch64-linux-gnu-g++-13`, `ar`, `pnpm`,
  `systemctl`, `tar`, `find`, `docker`) held byte-identical. The other six
  tools have no fixture yet; rustc's own row is verified by a direct unit
  test (`grammar.rs`'s
  `a_nested_bracket_value_after_a_space_keeps_the_whole_outer_group`).

  The trailing-residue rule above moved the same three named
  tools, checked by direct unit test
  (`a_nested_bracket_value_after_a_space_keeps_the_whole_outer_group`,
  `a_second_bare_bracket_group_glues_onto_the_nested_pair`,
  `an_all_caps_bare_word_glues_onto_the_nested_pair`); `corpus/rustc/1.97.1`
  and `corpus/fzf/0.44.1` are zero-loss and `must_value_name["--listen"]`
  still passes. `cpio` and `lsusb` have no fixture. 3 tools is a raw-shape
  count, not a full-`PATH` sweep; below the five-tool bar on its own but
  ships alongside a family that already cleared it, docs/design.md §16.

### S-175: a usage form's OR alternation is joined with `||`

- id: S-175
- looks like: |
      nfsidmap: Usage: nfsidmap [-vh] [-c || [-u|-g|-r key] || -d || -l || [-t timeout] key desc]
- tools: nfsidmap
- handling: Open, counted only. No recognizer here reads `||` as an
  alternation separator (`parse_flag_alternation`,
  `parse_brace_alternation_group` both read a single `|`), so the whole
  bracket run past the first `||` is unparsed and the trailing `key desc`
  operand pair never reaches the tree as positionals; the flags `-c`,
  `-d`, `-l` and `-v` (glued to `h` as a required value, below
  `parse_bundled_shorts`'s own `MIN_CLUSTER_MEMBERS` floor) are still
  recovered correctly by the ordinary single-dash reading and nothing
  currently rendered is lost, since the full line still prints verbatim
  in USAGE. Below the five-tool floor, so no fix ships.
- fleet: raw grep over `audit/queue-captures/` (2299 readable tool
  directories), 2026-09-13: 1 tool, `nfsidmap` itself. `gh`, `docker`,
  `dockerd` and `git-lfs` also contain `||` somewhere in their help text,
  none of it a usage-line alternation (shell examples). `[` was also
  checked and is not a member. `double-pipe-usage-alternation`
  (`xtask/src/detector/double_pipe_usage_alternation.rs`) generalizes the
  shape as a measurement-only detector.

### S-176: a table row with no placeholder takes its description's first word as a value

- id: S-176
- looks like: |
      -f mmap is backed by FILE
      -c specifies query class for non-IN data
      -a is equivalent to -v -t ANY
- tools: memhog, host, kpartx, numastat, savelog
- handling: Fixed, inside a document with no `--long` row anywhere
  ([`document_has_no_long_row`]) and at least two short-only `HelpText`-
  sourced flags (`MIN_TABLE_ROWS`). A row with no genuine placeholder at
  all still reads the first bare word of its own description as a value
  (`-f mmap is backed by FILE` to `-f` valued `"mmap"`), and the real
  description is lost outright once that first word is spent. The row's
  own text is never trusted to say what the value is — the tool's own
  usage line is, read by the exact grammar and bundle/alternation logic
  [`extract_usage_flags`] already uses everywhere else
  ([`usage_derived_value_for_short`]), covering all four usage spellings:
  a glued uppercase run (`[-fFILE]` → `FILE`), a spaced placeholder
  (`host`'s `[-c class]` → `class`), a glued optional group (`numastat`'s
  `[-s[<node>]]` → `<node>`, Optional), and no placeholder at all, whether
  alone (`[-r]`), in an alternation (`kpartx`'s `[-a|-d|-u|-l]`), or in a
  bundle (`host`'s `[-aCdilrTvVw]`) — all three read boolean. A letter the
  usage line never names at all (`host`'s own `-A`/`-s`/`-U`/`-4`/`-6`)
  gets no change at all: no evidence, no guess. The row's own remainder
  becomes the description either way, minus one leading occurrence of the
  usage value when the row's own text happens to open with it too, in
  whichever spelling that row uses for it — bare (`savelog`'s `-r rolldir
  - use rolldir...`), bracketed (`lsof`'s `-F [f] select fields; -F? for
  help`, whose Optional `f` would otherwise be printed twice) or angled
  ([`strip_leading_value_spelling`]). A row packing a second
  flag by a real two-plus-space column gap (`lsof`'s own multi-column
  `-T`/`-U`/`-v` summary line) is refused rather than read as one row's
  description; a single-spaced mention of another flag in ordinary prose
  (`kpartx`'s `-l list partitions ... added by -a`) is not mistaken for
  that shape.
- fleet: Tree-level: 5 tools (`memhog`, `host`, `kpartx`, `numastat`,
  `savelog`), each verified by its own unit test in
  `mandible-extract/src/help_text/sections/repair.rs` (`host` also by
  `corpus/host/9.18.39`, promoted straight in — never `[xfail]`). Clears
  the five-tool bar (AGENTS.md §3.1) on that count; not swept fleet-wide
  with `xtask coverage`. A raw-text grep over
  `audit/queue-captures/*/0.std*` for a single-dash-letter row followed by
  one space and a lowercase bare word reads 62 tools — an explicit upper
  bound on the raw shape, not a tree-level count; most of those 62
  (`ffmpeg`, `ffplay`, `ffprobe`, `python3.12`, `qemu-aarch64-static`, …)
  carry a `--long` row elsewhere and never reach this repair's own gate.
  `host`'s own `-A`, `-s`, `-U`, `-4`, `-6`, named in no usage line,
  read boolean with the whole row as the description when the usage line
  names other flags and the row has prose past the guessed value
  (`corpus/host/9.18.39-unlisted`).
  Zero-loss checked against `git diff`'s own field-level list on every
  corpus fixture: no `value_name` went from something real to
  nothing anywhere except `memhog`'s own already-fenced S-172 case (S-177
  gained, `lsof`'s own `-F` gained a description with its value
  untouched), and `Xvfb`/`mksquashfs`/`sqfstar` stayed byte-identical
  (`pty_screenshot.py`, before/after diff empty).

### S-177: a usage synopsis's lowercase operand tail, unlabelled and nested

- id: S-177
- looks like: |
      memhog [-fFILE] [-rNUM] [-H] size[kmg] [policy [nodeset]]
- tools: memhog
- handling: Fixed, for one narrow case: a single-physical-line *unlabelled*
  synopsis (no `usage:` marker, no continuation line). `extract_positionals`
  never reads a lowercase operand tail — its own ALL-CAPS/`<...>` loop
  refuses `size[kmg]` and the nested `[policy [nodeset]]` outright, and the
  existing tail-recovery fallbacks both decline it too:
  `recover_primary_tail_operands`'s own bracket trim is not depth-aware and
  refuses a nested group rather than misreading it;
  `recover_trailing_multiword_operand` requires a sibling flag group
  already showing an identical multi-word-value shape, which this usage
  line has none of. `recover_lowercase_tail_positionals`
  (`mandible-extract/src/help_text/sections/multiword.rs`) reads the
  required lead word (`size`, its own glued bracket suffix `[kmg]` kept
  visible in the verbatim `usage` text rather than folded into the name)
  then flattens every further bracket group's words into an ordered list
  of optional positionals — design §7 Tier B rule 17's own ruling for
  `[A [B]]`, since position already carries the dependency. Gated on a new
  `unlabelled_single_line` flag threaded through `extract_positionals`
  (never inferred from `primary_lines` alone), so this fallback is never
  reached for an ordinary labelled tool's own single-line form, whatever
  convention that tool happens to use for its own operand names. The
  primary-line bookkeeping that licenses positional recovery at all
  (`primary_synopsis_lines`) was previously computed only for a labelled
  usage block; a single-physical-line unlabelled synopsis now also
  qualifies, since the existence oracle's own synopsis scanner
  (`xtask::existence::synopsis_lines`) already attests such a line via the
  same `looks_like_unlabeled_synopsis_line` the tier itself uses, so an
  operand recovered from it is not reported as invented. `memhog`'s own
  `Policies: preferred-many local interleave membind preferred default`
  line, which the raw capture would otherwise simply drop once it stops
  being swallowed into the root description (AGENTS.md §3.9), becomes the
  `policy` positional's own `choices` via `attach_policies_line_choices` —
  narrowly scoped to that literal label, not a generalized colon-list
  recognizer (S-168's own general case was declined as materially larger
  and riskier than this item's scope).
- fleet: Not measured with `xtask coverage`. A raw-text grep
  over `audit/queue-captures/*/0.std*` for an unlabelled single-line
  synopsis whose tail carries a lowercase word followed by a nested
  bracket pair reads 48 tools — an upper bound on the raw shape, not a
  tree-level count; most carry a labelled `usage:` line or a multi-line
  synopsis and so never reach `unlabelled_single_line`. Tree-level: one
  tool, `memhog`, verified by the same
  `memhog_flags_positionals_and_root_description_all_land_correctly` test.
  Below the five-tool bar; shipped as a gated exception (docs/design.md
  §16) alongside `corpus/memhog/2.0.18`, promoted out of `[xfail]`,
  audited by the maintainer ("yeah this one needs full revision").

### S-178: a genuinely two-flag repeated-letter coincidence loses its value

- id: S-178
- looks like: |
      -c                     turns off key-click
      -cc int                default color visual class
- tools: Xvfb
- handling: Open defect, declined. `Xvfb` documents an unrelated
  bare `-c` boolean ("turns off key-click") on its own row, which is exactly
  the evidence `repair_repeated_character_flags` (S-035) requires to treat
  `-cc`'s swallowed value `"c"` as a repeated-verbosity spelling
  (`documents_bare_boolean`); it rewrites `-cc` to a valueless boolean
  spelling and `int`, the flag's real value, is dropped outright, not even
  left in the description. `-c` and `-cc` are two unrelated flags that
  happen to share the repeated-letter shape by coincidence, the exact
  ambiguity S-035's own doc comment names as unresolvable by token shape
  alone (`lessecho`'s genuine `-nn`). `repair_single_dash_long_options`
  never gets a turn either: its own condition 6 defers any
  `value_repeats_short` shape to the repeated-character repair. A safe fix
  needs a second, independent signal that `-cc int` is a real value-taking
  flag rather than a verbosity level — not found. `-deferglyphs
  [none|all|16]` on the same table (raised alongside `-cc`) is
  not a defect: it already reads its bracket value correctly, recovered by
  S-145's own placeholder-gap widening, verified against
  `mandible Xvfb`.
- fleet: Not measured fleet-wide; a raw-shape count of 1 tool, Xvfb, is the
  only evidence. Below the five-tool bar. `corpus/Xvfb/audit-seed`
  does not assert `-cc`, so leaving this open costs no fixture regression.

### S-179: headed blocks of undescribed invocation lines name the subcommands

- id: S-179
- looks like: |
      Example usage:
        brew search TEXT|/REGEX/
        brew info [FORMULA|CASK...]
        brew install FORMULA|CASK...

      Further help:
        brew commands
        brew help [COMMAND]
- tools: brew
- handling: Fixed. A block under a heading ending in a colon, every
  non-blank line of which is either `<tool> <lowercase word> ...` or a
  reference line (a bare URL, `man <tool>`), names those words as
  subcommands (`invocation_block.rs`). The tool name is the one the
  pipeline resolved, not a literal. At least two distinct words are
  required, a repeat (`install`) folds into one node, and each word must
  occur in the raw text. Nodes are `invocation_attested`, never
  `heading_attested`, so no `<tool> <word> --help` is ever sent
  (docs/design.md section 6, test
  `invocation_block_child_is_never_heading_attested_and_never_probed`).
  `Example usage:` is read by the usage scanner as an extended usage
  label (S-151); its rows stay usage forms and also name subcommands. The
  S-071 fence holds: a heading that is exactly `Example`/`Examples`, a
  literal `Usage:` and a `Synopsis`/`Syntax` heading are never read this
  way, and one line that is not an invocation of the tool refuses the
  whole block. Flags on a row (`install --verbose --debug FORMULA|CASK`,
  `create URL [--no-fetch]`) are not attached to their subcommand: the
  usage-flag reader would give the operand to the last flag as its value,
  which the help never says. Running `brew commands` for the full list is
  not an argv section 6 allows, so only the 13 names the text spells out
  (search, info, install, update, upgrade, uninstall, list, config,
  doctor, create, edit, commands, help) are in reach. Fixture:
  `corpus/brew/7.0.2`, transcribed from issue #163 because brew is not
  installed on the dev box.
- fleet: no tool on the dev box gained or lost anything in the full-PATH
  sweep of 2270 tools (no tool installed here prints this shape); no other
  corpus fixture changed.

### S-180: a value spec spells an alternation of angle placeholders

- id: S-180
- looks like: |
      -p <PID>|<pattern>   to show process info
      flock [options] <file>|<directory> <command>
- tools: numastat, dmsetup, dnsmasq, eject, flock, hardlink, unshare
- handling: Fixed. A value token that opens with an angle placeholder keeps
  every glued `|<other>` placeholder ([`take_rest_value_token`]), so `-p`
  carries `<PID>|<pattern>`. A usage operand spelled the same way is named
  by its alternatives joined with `|` (`alternation_name` in `usage.rs`),
  so the second alternative is not dropped. The existence check attests
  such a name when each part occurs in the raw text.
- fleet: 7 tools moved in the full-PATH sweep, all by field-level change
  (value or operand names), none by count. `numastat`'s bracketed operand
  still reads `required`, a separate defect.

### S-181: a row names a run of flags by its two ends

- id: S-181
- looks like: |
      -1 .. -9   - compression strength or memory usage (default: 9)
      -0 ... -9  compression preset; default is 6
      -0 to -9, -11  Compression level (level 11, zopfli, is much slower)
- tools: savelog, bzip2, bunzip2, bzcat, bzless, bzmore, xz, unxz, xzcat, lzma, unlzma, lzcat, streamzip, pigz, unpigz
- handling: Fixed. A flag row whose head is exactly `<flag> <sep> <flag>`,
  the separator being `..`, `...`, `…` or the word `to`, optionally followed
  by `, <name>` items, is one flag with a range (`parse_range_head`). The
  entity keeps the author's names as spellings, the start included, and
  holds the two ends as `range`, whose start is always one of the
  spellings. Nothing between the ends is computed, so `-1 .. -9` is not nine
  flags. A head with a value, a bracket or an `=` is not a range. The range
  never joins the alias-pair fold. It draws as `<start> ... <end>` after the
  other long names and stays on the main line of a stacked row, and search
  finds both ends. Before, `-1 .. -9` read as `-1` with the value `..`, and
  `pigz`'s `-0 to -9, -11` as `-0` with the value `to`.
  Fixtures: `corpus/savelog/5.17`, `corpus/pigz/2.8`.
- fleet: 15 rows in 15 of 2299 captured `--help` texts of PATH tools. 13
  use `..` or `...` (`bzip2` and its four wrappers, `xz` and its five
  wrappers, `streamzip`, `savelog`), 2 use `to` (`pigz`, `unpigz`). No row
  pairs the range with an alias; `pigz`'s `, -11` is an extra name.

### S-182: an operand is described by a `name - text` table row

- id: S-182
- looks like: |
      Usage: savelog [-q] file ...
      	-q         - suppress rotation message
      	file 	   - log file names
- tools: savelog
- handling: Fixed. A usage operand with no description takes the text of the
  one row whose first token is its name followed by `- `
  (`describe_positionals_from_name_rows`). Two matching rows leave it
  undescribed.
- fleet: 1 tool (`savelog`), no losses in the full-PATH sweep.

### S-183: a trailing operand behind valued flag groups or a wrapped usage entry

- id: S-183
- looks like: |
      Usage: savelog [-m mode] [-u user] [-q]
                   [-n] file ...
      xfs_copy [-L logfile] source target [target ...]
- tools: savelog, eqn, geqn, neqn, fc-validate, fc-query, chattr, grops, grotty, infocmp, preconv, soelim, toe, showmount, xfs_bmap, xfs_copy
- handling: Fixed. `recover_primary_tail_operands` joins the physical lines
  of a wrapped primary entry, and accepts a bracketed `-X word` group
  ahead of the run when the run's last operand carries a repetition
  marker. A repeated operand name merges into one repeatable operand
  (`target [target ...]`). A nested alternation ahead of the run still
  refuses the line.
- fleet: 16 tools gained 17 operands in the full-PATH sweep, no losses.

### S-184: one bracket group holds several valued flags side by side

- id: S-184
- looks like: |
      create <dev_name>
          [-j|--major <major> -m|--minor <minor>]
          [--addnodeonresume|--addnodeoncreate]
- tools: dmsetup
- handling: Fixed. A whole-line bracket group that carries a value word
  and then a second flag-shaped word is split into one flag spec per
  flag (`split_adjacent_flag_specs`), so `-m|--minor <minor>` is no
  longer swallowed into `--major`'s value. A word after an alias
  separator (`|`, `,`) never opens a piece. A whole-line bracket of
  nothing but two or more long spellings (`split_long_only_alternation`)
  keeps each as its own flag, the same pairing rule a group inside a
  longer line follows (one short with one long, nothing else paired).
- fleet: 1 tool gained 2 flags (dmsetup 65 -> 67: `create -m|--minor`,
  `resume --addnodeonresume` and `--addnodeoncreate` as two flags), no
  losses in the full-PATH sweep.

### S-185: a bracket of signs then letters is a mode operand

- id: S-185
- looks like: |
      Usage: chattr [-RVf] [-+=aAcCdDeijPsStTuFx] [-p project] [-v version] files...
- tools: chattr
- handling: Fixed. A self-closed bracket that opens with a run of two
  or more of `-`, `+`, `=` holding at least one `+` or `=`, followed by
  letters or digits only, is an optional operand kept verbatim
  (`sign_run_operand`); the help gives it no name. It no longer reads
  as a flag spelled `-+` with the value `aAcCdDeijPsStTuFx`. A pure
  dash run (`--force`) and a sign run with no letters (`[-+]`) stay
  flags. The operand is placed ahead of the ordinary operands without
  hiding the trailing `files...` from the tail recovery.
- fleet: 1 tool gained 1 operand and lost 1 flag in the full-PATH sweep
  (chattr 6 -> 5 flags, the fabricated `-+`; 1 -> 2 operands).

### S-186: a value placeholder's comma-list tail is part of the value

- id: S-186
- looks like: |
      --dhcp-range=<ipaddr>,...
      --dhcp-pxe-vendor=<vendor>[,...]
      --shared-network=<iface>|<addr>,<addr>
- tools: dnsmasq, dpkg, dpkg-buildpackage, dpkg-genbuildinfo, dpkg-genchanges, pmap, as
- handling: Fixed. An angle placeholder (and a glued `|<other>` run)
  keeps a comma-list tail that follows it with no whitespace: `,...`,
  `,<name>` (repeated) or `[,...]` / `[,<name>]`
  (`glued_list_tail`). The tail says the value is a comma-separated
  list, so dropping it lost information. A comma followed by anything
  else (`,-f`, an alias) is not a tail. A value token whose last `<` has
  no `>` before the whitespace cut (`set:<tag>,<mac address>`) runs on to
  the next `>` when at most three plain words sit between
  (`unclosed_angle_end`).
- fleet: 6 tools changed value names in the full-`PATH` sweep of 2270
  tools (dnsmasq 25 flags, dpkg, dpkg-buildpackage, dpkg-genbuildinfo,
  dpkg-genchanges, pmap), no flag, positional or subcommand count
  moved; each read against raw help.

### S-187: a block printed repeatedly under one heading is one block

- id: S-187
- looks like: |
      generic raw video demuxer AVOptions:
        -framerate         <video_rate> .D.........  (default "25")
      generic raw video demuxer AVOptions:
        -framerate         <video_rate> .D.........  (default "25")
- tools: ffplay, ffprobe, rg, jpackage, update-xmlcatalog, llvm-symbolizer-18, llvm-addr2line-18, mpathpersist
- handling: Fixed. Rows identical in every field under the identical
  heading fold to one, at the first occurrence's position
  (`help_text::fold_repeats`, every entity kind). Rows with no heading are
  under the identical (absent) heading and fold the same way. Rows that
  differ in any field and rows under different headings stay separate.
  Fixture `corpus/ffplay/6.1.1-3ubuntu5-repeat`, contract
  `must_one_row_in_group`.
- fleet: ffplay 1136 to 818 flags, ffprobe 1128 to 810 (both excluded from
  the sweep diff at the 10 s cap, measured by the classifier), rg 142 to
  136, jpackage 51 to 49, llvm-symbolizer-18 and llvm-addr2line-18 46 to
  45, update-xmlcatalog 14 to 13, awk, gawk, nawk and getopt 1 each; the
  folded rows are exact repeats in the raw help and each is still
  rendered once. lsof and tree lose their doubled `--` under S-096.

### S-188: rows after a flag's nested choice table keep the heading

- id: S-188
- looks like: |
      aarch64linux:
        --fix-cortex-a53-843419[=full|adr|adrp]      Fix erratum 843419
                                                     full (default): Use both
                                                     adr: Only use the ADR
        --no-apply-dynamic-relocs    Do not apply link-time values
- tools: ld, ld.bfd, aarch64-linux-gnu-ld, aarch64-linux-gnu-ld.bfd
- handling: Fixed. A headed flags block that ends at a nested table under
  its last row hands the nested lines to the block scanner; the flag rows
  resuming at the block's own indent take the block's heading as their
  group (`BodyScan::resume_group`) instead of reading as a headingless
  block. Fixture `corpus/ld/2.42-emulations`.
- fleet: ld, ld.bfd and the two aarch64-linux-gnu names carry
  `--no-apply-dynamic-relocs`, `-z force-bti` and `-z pac-plt` under each
  emulation heading instead of 21 group-less repeats; no flag count moved.

### S-189: a strict `<tool> help <COMMAND>` line opens `help <word>` probes

- id: S-189
- looks like: |
      Further help:
        brew commands
        brew help [COMMAND]
      jfr help [<command>] (aliases --help, -h, -?)
- tools: brew, jfr, gem
- handling: Fixed. A help text with a line that opens with the tool's own
  name, then `help`, then one slot (`[COMMAND]`, `<command>`, `<command...>`
  or a bare all-caps `COMMAND`), then nothing, a parenthetical or a column
  gap and a description, is a strict help line (`help_word.rs`). A sentence
  that quotes the argv ("See 'git help <command>'") opens with another word
  and never matches. Each subcommand the same text names by invocation and
  not by heading gets `help_word_attested`, except the word `help`. Such a
  node is probed as `help <word>` and never as `<word> --help`
  (docs/design.md section 6 rule 2c), so it gains its own flags and
  description. A flag-bearing text still needs the parser to read it:
  `jfr help metadata` is probed and its flag rows now read (S-196), and
  `jfr print` is a command like its siblings (S-239). `gem` prints the line, names no word by invocation, and gains
  nothing. A bare flag followed by a one-member bracket group never takes
  an option-list word (`[options]`, `[flags]`) as its value, so `Usage: brew
  search, -S [options] ...` keeps `-S` value-free
  (`corpus/brew/7.0.7-search-alias`). The prose paragraph after a
  `Usage:` line is not read as the node description. Fixtures: `corpus/brew/7.0.7`, `corpus/jfr/17.0.20`.
- fleet: the full-`PATH` coverage sweep reads each tool's root only, so it
  cannot see this change. 2301 captures hold two strict lines (`gem`, `jfr`),
  plus `brew`, which is not in the captures. The `-S [options]` guard: the
  raw-capture grep finds only the two brew fixtures.

### S-190: pipe-joined alias group, one-space description gap

- id: S-190
- looks like: |
      -? | -h | --help | -help to print this help message
- tools: jinfo, jstack, jdb, jps, jrunscript
- handling: Fixed. `find_pipe_alias_single_space_gap` is the last finder in
  `find_description_gap`'s chain, so it runs only when every other finder
  found nothing: two or more bare spellings joined by ` | `, then at least
  two words, the first not a bracketed placeholder and carrying a lowercase
  letter. The description starts after the last spelling, so the group is
  one value-free flag with its own text instead of the word `to` read as a
  value. A lone trailing token (`-a | -b FILE`) stays that flag's value.
  `corpus/jinfo/17.0.20` pins it.
  The same cut applies when the spellings are joined by single spaces instead of
  pipes, from three spellings on and with a tail of plain words (no dash words,
  no digits): `-? -h --help -help to print this help message`.
- fleet: the pipe-joined row appears in jinfo alone; the space-joined row moved
  jstack, jdb, jps and jrunscript, 2026-11-02.

### S-191: ALL-CAPS placeholder after a single dash is one spelling

- id: S-191
- looks like: |
      -COLUMN, --columns=COLUMN
- tools: pr
- handling: Fixed. An ALL-CAPS run of three or more letters after one dash,
  which the same row names again as `=RUN`, is one single-dash spelling
  (`-COLUMN`), not `-C` with the value `OLUMN`. The comma-glued value rule
  (S-116) skips an all-uppercase run, so the value stays `COLUMN`.
  `corpus/pr/9.4` pins it. `grep`'s `-NUM` row is unchanged: the repeat sits
  in its description, outside the spec cell (read by S-221).
- fleet: pre-check sweep of the 36 tools with a `+`-led or `-WORD` row: `pr`
  alone moved, zero losses.

### S-192: a short flag row whose description is only a second short flag

- id: S-192
- looks like: |
      -u <username> -p <password>
- tools: pastebinit
- handling: Fixed. A row of one short flag with a value, whose description
  text is exactly another short flag and its value, is two flags on one row
  and neither has a description. The second was read as the first's
  description and never reached the tree. Both flags must be single-dash
  single-character spellings, so a long flag in the description position
  (`--id <id> --local <local>` on a wrapped usage line) is untouched.
  Fixtures: `corpus/pastebinit/1.6.2`, `corpus/pastebinit/audit-seed2`.
- fleet: not measured

### S-193: a flag row's description starts one space after its value, at the table's column

- id: S-193
- looks like: |
      -I DIR         add the directory to the include search path
      --include FILE add an #include file before preprocessing
- tools: bpftrace, killsnoop.bt, naptime.bt, opensnoop.bt, tcpaccept.bt, tcpretrans.bt, threadsnoop.bt, Xvfb, nstat, systemctl
- handling: Fixed. A row with no column gap of its own, in a block where at
  least three flag rows (and at least half of the gapped ones) start their
  description at one byte column, is split at that column when the text
  before it is a two- or three-token flag spec and the text after reads as a
  sentence (three or more words, opening with a letter). The whole line used
  to read as the spec and the description never reached the tree. Tab-aligned
  blocks are left alone. The same column splits a bare command row (a command
  name and uppercase placeholders, then a sentence) in a command block, so
  `set-property UNIT PROPERTY=VALUE... Sets ...` is a subcommand. Fixtures:
  `corpus/tcpretrans.bt/0.20.2`, `corpus/systemctl/255`.
- fleet: not measured beyond the corpus and the `--tools`-pinned pre-check.

### S-194: every usage form opens with the same program word, not the node's name

- id: S-194
- looks like: |
      USAGE:
          bpftrace [options] filename
          bpftrace [options] - <stdin input>
          bpftrace [options] -e 'program'
- tools: tcpretrans.bt, killsnoop.bt, naptime.bt, opensnoop.bt, tcpaccept.bt, threadsnoop.bt
- handling: Fixed. With the node's name known, a usage line that opens with
  the same bare program word the first form opened with starts its own form
  instead of joining the one above, so the three forms stay three entries and
  the first form's operand (`filename`) reaches the tree. Refused without a
  known node name (S-037's own limit) and when the word is a path, a bracket
  or a flag. Fixtures: `corpus/tcpretrans.bt/0.20.2`.
- fleet: not measured beyond the corpus and the `--tools`-pinned pre-check.

### S-195: a usage form's own one-line description, indented under it with no punctuation

- id: S-195
- looks like: |
      Usage: /usr/bin/ranlib [options] archive
       Generate an index to speed access to archives
- tools: gcc-ranlib-13, ranlib, gcc-ranlib, aarch64-linux-gnu-ranlib, aarch64-linux-gnu-gcc-ranlib, aarch64-linux-gnu-gcc-ranlib-13, aarch64-linux-gnu-addr2line
- handling: Sentences with `. , ' /` also count when they form the unbroken
  run of indented lines straight after the usage line
  (`Convert addresses into line number/file name pairs.` then `If no
  addresses are specified on the command line, they will be read from
  stdin`); a line the description already holds is not repeated. The
  binutils footer stays a trailing paragraph of the description (S-165).
  Original handling: Fixed, and the S-152 `ranlib` remainder with it. A line indented
  under the usage form that is five or more plain words with a capital first
  letter, no terminal punctuation, no flag, no ALL-CAPS placeholder and no
  column gap is the form's description, not synopsis. It leaves the usage
  entry (which lets the `archive` operand reach the tree) and is relocated to
  the head of the node description, so nothing is dropped. `unzip`'s wrapped
  continuation (`... to exdir;`) carries brackets and closing punctuation and
  stays in usage. Only under a labelled usage block: `corepack`'s command rows
  (an unlabelled `corepack disable [...]` row, description beneath) are not a
  usage form's description and are left as before. Fixtures:
  `corpus/gcc-ranlib-13/2.42`, `corpus/corepack/0.34.6` (still `[xfail]`).
  The punctuated run may also open lowercase, as prose that runs on from the
  usage line (`Usage: pigz [options] [files ...]` then `will compress files in
  place, ...`): all four lines move to the description, the usage stays the
  first line. Fixture: `corpus/pigz/2.8`.
- fleet: the root sweep of 2271 PATH tools gained one operand on each of 2 (`pigz`, `unpigz`) and lost nothing, 2026-11-02.

### S-196: an `Example usage:` label above sample lines hides the synopsis

- id: S-196
- looks like: |
      Display event metadata
       jfr metadata [--categories <filter>]
                    [--events <filter>]
      Example usage:
       jfr metadata --events 'Thread*'
- tools: jfr
- handling: Fixed. The extended usage label (S-151) also accepts `Example
  usage:`, so the first labelled line was the examples and the synopsis above
  it was never the usage; its headingless flag rows then went unread. When
  the label is an `Example(s) usage:` one and an unlabelled synopsis line
  precedes it, the synopsis is the usage. A text whose only usage is the
  `Example usage:` block keeps it (`corpus/brew/7.0.2`). Fixture:
  `corpus/jfr/17.0.20`.
- fleet: the full-`PATH` coverage sweep reads each tool's root only, so it
  cannot see this change. 2301 captures hold two such labels (`brew`, `jfr`).

### S-197: `[-t a | b | c]` in a synopsis lists the choices of `-t`

- id: S-197
- looks like: |
      usage: ssh-keygen [-t dsa | ecdsa | ecdsa-sk | ed25519 | ed25519-sk | rsa]
      usage: tcpdump [ -Q in|out|inout ]
- tools: ssh-keygen, tcpdump
- handling: Fixed. One bracket holding a flag and its value word, then `|`
  alternatives, is the flag's choice list when every word is a lowercase
  literal (`is_literal_choice_value`). The flag kept only the first word as its
  value before. A placeholder alternative (`sftp`'s `[-s subsystem | sftp_server]`)
  fails the literal test, so the group is left alone, and so does a pair
  (`pdb`'s `[-m module | pyfile]` is a value and an operand): a list names at
  least three words. The pass lives in
  `help_text/sections/per_form.rs` and reads only flags a synopsis alone
  produced. Fixtures: `corpus/ssh-keygen/9.6p1`, `corpus/tcpdump/audit-seed2`.
- fleet: a `--tools` pre-check over 255 tools (every corpus tool, every `sg_*`
  tool, the ssh family) moved two tools and lost none.

### S-198: a flag that opens several usage forms with different lowercase words

- id: S-198
- looks like: |
      ssh-keygen -M generate [-O option] output_file
      ssh-keygen -M screen [-f input_file] [-O option] output_file
      ssh-keygen -Y sign -f key_file -n namespace file [-O option] ...
      ssh-keygen -Y verify -f allowed_signers_file -I signer_identity
- tools: ssh-keygen
- handling: Fixed. A flag that directly follows the program word in two or more
  forms, where every value the flag takes anywhere is a lowercase literal and
  the values differ, selects the form by a fixed word. Those words are its
  choices and `value_name` is cleared, as the S-147 merge does for the same
  case. A flag deep in a form with different lowercase words (`-n principals`,
  `-n namespace`) is a placeholder and is not read this way. Fixture:
  `corpus/ssh-keygen/9.6p1`.
- fleet: a `--tools` pre-check over 255 tools moved ssh-keygen only (`-M`,
  `-Y`) and lost none.

### S-199: operands that close a usage form, and an operand only some forms have

- id: S-199
- looks like: |
      ssh-keygen -M generate [-O option] output_file
      ssh-keygen -k -f krl_file [-u] [-z version_number] file ...
      sg_test_rwbuf [--addrd=AR] --size=SZ DEVICE
      sg_test_rwbuf DEVICE SZ [AW] [AR]
- tools: ssh-keygen, sg_test_rwbuf, awk, resolvconf, rpcgen, jmap, ar, cp, fuser, ip, dcb, renice, sg_luns, bpftrace, fdisk, llvm-ar, pvscan, vgchange, vgck, git, jq, xdg-open, apt-cache, busybox, choom, chown, flock, groff, jps, jstat, rpcinfo, runuser, scriptreplay, ssh-agent, xxd, find, uconv, tcpdump, pod2man, pdb3, fsck, ntfsfallocate, host, llvm-size, llvm-modextract-18, brew
- handling: Fixed. Each usage form is read on its own. A bare lowercase word or
  bracketed operand after the form's last flag is an operand when the same name
  closes two or more forms and no other lowercase word sits beside it (`list
  partition table(s)` is prose). A flag value is never an operand: a bare flag
  eats the next word when the flag takes a value. An operand that is missing
  from some form, or bracketed in any, is not `required` at the root
  (`sg_test_rwbuf`'s `SZ`, `cp`'s `DEST`, `ip`'s `OBJECT`). `required` has no
  contract field, so the blessed snapshots pin it. A form line that ends in a
  tab and a description (`ethtool -s|--change DEVNAME<TAB>Change generic
  options`) closes the form: the deeper-indented `[ keyword value ]` lines
  below it still give flags their choices (`[ --src a | b | c ]`) but name
  no operand. An operand written in brackets, in angle brackets (`<jq
  filter>` keeps its space), in a brace group (`{ file | URL }`) or in capitals
  is admitted from a single form, after the form's last flag or its
  `[options]` placeholder, and a nested group (`[<upstream> [<branch>]]`)
  names one operand per name; a new operand takes its place in usage order.
  A single-form usage reads the same bracketed operands (`find`'s
  `[path...] [expression]`); a group right after a glued flag alternative
  (`{[rulesfile]|-c [runcmd]}`) is that flag's value. Bracketed bare words
  right before a `<command>` placeholder are command words (`usbip`'s
  `[version] [help] <command>`), and `pkg1 [pkg2 ...]` is one list `pkg`.
  A tab after the
  `Usage:` label is not a description gap. Fixtures:
  `corpus/ssh-keygen/9.6p1-forms`, `corpus/sg_test_rwbuf/1.20`,
  `corpus/ethtool/6.7`, `corpus/cgi-fcgi/2.4.2`, `corpus/jq/1.7-operands`,
  `corpus/xdg-open/user`, `corpus/git/2.43.0-operands`, `corpus/find/4.9.0`.
- fleet: a `--tools` pre-check over 255 tools gained operands on five tools
  and lost none. It cannot see `required`; 21 corpus snapshots lost a
  `required: true`, each read against its raw usage text. A full-PATH sweep
  (2271 tools) for the single-form extension gained operands on 26 tools
  and lost none; each was read against its raw usage. Dropping the
  two-forms gate for bracketed operands (`find`, `uconv`, `tcpdump`,
  `pod2man`, the llvm `<input files>` family) was measured on the full PATH
  (2271 tools): 200 operands gained on 153 tools, 0 lost, no flag or
  subcommand moved; sampled against raw `--help`.

### S-200: single-dash row whose value is a glued run of placeholder groups

- id: S-200
- looks like: |
      -flag [+|-]<name>    to enable or disable the named VM flag
      -flag <name>=<value> to set the named VM flag to the given value
- tools: jinfo
- handling: Fixed. A single-dash long option row (`-flag`) takes its value from
  the row's own text, and the placeholder is the whole run of bracket and angle
  groups glued together with no space, an `=` between groups allowed:
  `[+|-]<name>`, `<name>=<value>`. A glued angle group makes the value
  required. Two rows with the same spelling stay two rows. Fixture:
  `corpus/jinfo/17.0.20`.
- fleet: a `--tools` pre-check moved jinfo only and lost none; the nine
  controls are byte-identical.

### S-201: a `<no option>` row describes the bare invocation

- id: S-201
- looks like: |
      where <option> is one of:
          -flags               to print VM flags
          <no option>          to print both VM flags and system properties
- tools: jinfo
- handling: Fixed. A row whose spelling is a bracketed phrase naming no
  option (`<no option>`, `(no options)`, `[no arguments]`), followed by a
  column gap and a description, is not a flag and ends the flag block. Its text
  joins the node description as `With no option: <description>`, so nothing is
  dropped. A one-space mention inside a sentence (`mksquashfs`'s `(no options)
  (deprecated ...)`) is prose and is left alone. Fixture:
  `corpus/jinfo/17.0.20-no-option`.
- fleet: the corpus and a `--tools` pre-check over 1270 tools found one tool
  with the row (`jinfo`).

### S-202: `key=value` operands declared in the usage line

- id: S-202
- looks like: |
      jfr configure [--interactive] [option=value]* [event-setting=value]*

        option=value            The option value to modify.
- tools: jfr
- handling: Fixed. A `key=value` word in the usage line (`[option=value]*`)
  declares an operand, never a flag. Each indented row that opens with that
  word, a column gap and a description becomes a repeatable positional that
  keeps the description (superseded by S-237: the rows are description
  text now). The rule needs a `key=value` word in the usage line,
  so a `dd`-style `bs=BYTES` table with no such usage stays as it was. The
  `key=<...>` list under a heading is not an operand: see S-205.
  Fixture: `corpus/jfr/17.0.20-configure`.
- fleet: a `--tools` pre-check over 1270 tools moved none, because it reads
  each tool's root and `jfr configure` is a subcommand page. The 329 corpus
  capture files hold one such page (`jfr help configure`).

### S-203: a choices block under a heading that names the plural of the value placeholder

- id: S-203
- looks like: |
      -W, --warnings=CATEGORY  report the warnings falling in CATEGORY

      Warning categories include:
        cross                  cross compilation issues
        no-CATEGORY            turn off warnings in CATEGORY
- tools: automake, automake-1.16, aclocal, aclocal-1.16, autoconf, autoheader,
  autom4te, autoreconf
- handling: Fixed. Ownership of a choices block had two proofs, the heading
  naming the flag or containing its value placeholder as a word. A third
  proof accepts a heading that ends in `:` and holds the plural (`s`, `es`,
  `ies`) of exactly one flag's placeholder of four or more letters. Two flags
  with that placeholder prove nothing. A row `prefix-PLACEHOLDER` joins the
  choices when the placeholder is the owner's own (`no-CATEGORY`); before this
  the block fell to the last flag (`--force-missing`, `--melt`). The same
  proof accepts a heading that holds a flag's long spelling as a word, singular
  or plural (`Languages include:` for `-l, --language=LANG`) when the word ends
  its phrase and the flag takes a value (`Show text segmentation:` does not own
  for `--text`; `Typical components:` does not for the valueless `--components`),
  and a block it
  owns may name its rows in quotes (`'Autoconf'`): the quotes drop and the
  description stays, never for an unowned block. Fixtures:
  `corpus/automake/1.16.5`, `corpus/autom4te/2.71`.
- fleet: a `--tools` pre-check over 1270 tools moved those 8, each read
  against its raw help. No other corpus fixture changed.


### S-204: an `=PLACEHOLDER` row inside a flag's sub-option table

- id: S-204
- looks like: |
      -a[sub-option...]	  turn on listings
                          s      include symbols
                          =FILE  list to FILE (must be last sub-option)
- tools: as
- handling: Fixed. A sub-row opening with `=` and an all-caps placeholder word
  (or `=<word>`), then a column gap and text, is the flag's value form, not a
  choice (S-049 reads lowercase `=value` rows as choices). It left the choices
  and its text joins the flag's description as `=FILE: list to FILE (must be
  last sub-option)`. Fixture: `corpus/as/2.42-listing`. The flag has no field
  for alternative value names yet.
  Only the sole `=`-prefixed row of a table whose other rows are not
  `=`-prefixed qualifies: an llvm cl::opt enum table (every row `=`-prefixed,
  `=DPP`) lists literal choices. Fixture: `corpus/llvm-profdata-18/18.1.3`.
- fleet: a `--tools` pre-check over as, llvm-ar-18, ar, ld, objdump, readelf
  moved only `as`, read against its raw help. No other corpus or audit capture
  holds such a row.

### S-205: a heading's `key=<placeholder>` rows are dashless flags

- id: S-205
- looks like: |
      Options for default.jfc:

        gc=<off|normal|detailed|high|all>

        locking-threshold=<timespan>
- tools: jfr
- handling: Fixed. Under a heading ending in `:`, two or more rows that are each
  one identifier, `=` and one `<placeholder>` are flags with no dash
  (`Dashes::None`, like the `@file` argfile flag, spec 4.5). The key is the
  spelling; `<a|b|c>` literal members are its choices, any other placeholder
  its value name; the heading is its group. The `=` is not stored: the row
  renders `locking-threshold <timespan>`, one space behind the spelling
  (spec 9.3 rule 6; superseded by S-237: the block is description text
  now). Not keyed to `jfr`: any such block qualifies.
  Fixture: `corpus/jfr/17.0.20-configure`.
- fleet: a `--tools` pre-check over 222 tools (every tool the change
  touched, the Java tools and the nine controls) moved none. No corpus or
  audit capture other than the two `jfr configure` pages holds such a block.

### S-206: a word grid no flag owns is root description text

- id: S-206
- looks like: |
      -f, --force-missing    force update of standard files

      Files automatically distributed if found (always):
        ABOUT-GNU           TODO                install-sh          mdate-sh
        ABOUT-NLS           ar-lib              libversion.in       missing
- tools: automake, automake-1.16
- handling: Fixed. Under a heading ending in `:` that no flag owns, rows of
  single words in columns (two or more rows, the first with three or more
  cells, cells split on two spaces or a tab, no phrase in any cell) are not
  choices of the flag above. The heading and every word, in reading order,
  join the node description. Before this `-f, --force-missing` carried
  `acconfig.h` and `aclocal.m4` and the other file names rendered nowhere.
  Fixture: `corpus/automake/1.16.5`.
- fleet: a `--tools` pre-check over 222 tools (the change's touched tools, the Java
  tools, the autotools and the nine controls) moved only automake and
  automake-1.16, each read against its raw help; no other corpus fixture changed.

### S-207: a comma row of independent long options, each documented again as its own row

- id: S-207
- looks like: |
      --warn-constructors, --error-execstack, --warn-execstack, --warn-rwx-segments
                                  Warn if global constructors/destructors are seen
      --warn-execstack            Generate a warning if creating an executable stack
- tools: ld
- handling: Fixed. A flag row of three or more long spellings, at least two
  of which another flag of the same node already carries, loses those
  spellings; the row keeps the rest and its description, and the others keep
  the rows that document them. Nothing the help says is dropped. A genuine
  alias row (`-Bstatic, -dn, -non_shared, -static`) has no spelling
  documented elsewhere and is untouched. Fixtures: `corpus/ld/2.42`.
- fleet: not measured beyond the corpus and the `--tools`-pinned pre-check.

### S-208: a usage form names the node and then its aliases, comma-joined

- id: S-208
- looks like: |
      Usage: brew search, -S [options] text|/regex/ [...]
- tools: brew
- handling: Fixed. The node's own word followed by a comma still names the
  node when the detail pane shapes a usage line, so the form shows as printed
  (`brew search, -S [options] ...`) instead of with the node's name
  prepended a second time (`search brew search, -S ...`). The tree keeps the
  usage text unchanged. Fixtures: `corpus/brew/7.0.7-search-alias` (tree),
  `a_usage_form_naming_the_node_with_an_alias_list_does_not_prepend` (pane).
- fleet: not measured; a pane-only change the coverage sweep cannot see.

### S-209: a bracket row of a short and a long spelling, then a second long spelling with the value

- id: S-209
- looks like: |
      [-n|--notable|--table {<table>|<table_file>}]
- tools: dmsetup
- handling: Fixed. A whole-line bracket row of exactly three `|` members, a
  bare short spelling, a bare long spelling and a long spelling followed by
  a value, is two flags: the first two are one option with two spellings and
  no value, the third is its own option and keeps the value. A row whose
  value follows the second member (`-U|--uid <uid>`), or with more members,
  is untouched. Fixtures: `corpus/dmsetup/1.02.185-create-stats`.
- fleet: not measured beyond the corpus and the `--tools`-pinned pre-check.

### S-210: a syntax legend under its own heading read as a flag's value list

- id: S-210
- looks like: |
      Probe specifier syntax:
              {p,r,t,u}:{[library],category}:function(signature):type
      Where:
              p,r,t,u    -- probe at function entry, function exit
              library    -- the library that contains the function
- tools: argdist-bpfcc, find
- handling: Fixed. A bare block under a heading ending in `syntax` or naming a
  `precedence` (`find`'s `Operators (decreasing precedence; ...)`), or made of
  three or more `name  -- meaning` rows, is a legend, not a list of values:
  its text joins the node description under its own heading and no flag
  receives choices from it. A flush example command that continues onto
  deeper lines (`argdist -H \`) no longer heads a block either, so its
  description words stop becoming a flag's choices (`-I`'s `processes`);
  jpackage's sample usages no longer invent a second `--type`. Fixtures:
  `corpus/argdist-bpfcc/0.29.1`, `corpus/jpackage/21.0.12.1-samples`,
  `corpus/find/4.9.0`.
- fleet: not measured beyond the corpus and the `--tools`-pinned pre-check
  (135 tools: bpfcc, jdk, rg; argdist-bpfcc and jpackage moved).

### S-211: a command list written as `<tool> <word> ...` rows, each over its description

- id: S-211
- looks like: |
      $ corepack <command>

      General commands

        corepack disable [--install-directory #0] ...
          Remove the Corepack shims from the install directory
- tools: corepack
- handling: Fixed. A run of three or more rows that start with the tool's
  name, each followed by an indented prose description, is never the usage
  form, and a `$ ` shell prompt before the tool's name no longer hides the
  real usage line. The commands heading over such a run now introduces its
  invocation table directly, so every row becomes a subcommand carrying the
  heading as its group. Each row's whole invocation line is its node's
  usage form (a node named by two rows carries both lines), and a second
  row's description is appended to the node's description after the first
  row's summary. Each row is also heading-attested by that command heading
  (clipanion's `━━━ General commands ━━━`, read as a plain heading), so
  the existing section 6 gate admits `corepack disable --help` and
  `corepack enable --help` and each shows its `--install-directory`.
  Fixtures: `corpus/corepack/0.34.6`, `corpus/corepack/0.34.6-subcommands`.
- fleet: not measured beyond the corpus and the `--tools`-pinned pre-check;
  the full-`PATH` sweep decides.

### S-212: single-dash words read as a short flag with a value

- id: S-212
- looks like: |
      -Bdynamic, -dy, -call_shared
                                  Link against shared libraries
      -Bsymbolic                  Bind global references locally
      -Tbss ADDRESS               Set address of .bss section
- tools: ld, gold, lto-dump, sginfo, screen, readelf, clang
- handling: Fixed. A run of four or more letters followed by `, -` and
  another single-dash spelling is one multi-letter spelling of an alias run
  (`-Bdynamic, -dy, -call_shared`, `-shared, -Bshareable`). Three or more
  table rows of one short letter, each glued to a different word and each
  with a description (`-Bsymbolic`, `-Bgroup`, `-Tbss`, gcc's `-Wcast-result`
  rows), are separate single-dash options; a value spaced after the name
  (`-Tbss ADDRESS`) stays on the option. The family needs one shared
  indentation column: rows glued to a parent's `-Farg` placeholder and
  indented deeper (`-Flogical`, `-Flba64`) are that flag's choices with
  their descriptions. Fixtures: `corpus/ld/2.42-single-dash`,
  `corpus/ld/2.42`, `corpus/lto-dump/13.3.0`, `corpus/sginfo/2.43`.
  A table row `-<letter><word>` is one single-dash option when the same document
  documents the bare `-<letter>` without a value (`-EB`, `-Map FILE/DIR`, `-MD`,
  `-Logfile`), unless the word is a case-mixed cluster of three letters or more.
  A lowercase single-dash word with a spaced ALL-CAPS value (`-fini SYMBOL`)
  keeps that value. Fixture: `corpus/ld/2.42-single-dash-values`.
- fleet: 20 of 2271 swept PATH tools moved (ld and gold in 8 binaries, clang in 5,
  lto-dump in 4, readelf in 2, screen), 2026-11-02.

### S-213: a heading drawn between two runs of box-drawing glyphs

- id: S-213
- looks like: |
      ━━━ Options ━━━━━━━━━━━━━━━━━━━━━━
        --install-directory #0    Where the shims are located
- tools: corepack
- handling: Fixed. A line of two or more box-drawing glyphs, a plain-word
  label and two or more glyphs again is the heading its label names, and is
  rewritten to `Label:` before layout analysis, so `Options` is the generic
  label (no group) rather than the whole rule kept as the flag's group. The
  page is `corepack disable --help` / `enable --help`; it is not reached
  live while design section 6 rule 0 does not probe `invocation_attested`
  command rows (maintainer decision), so `corpus/corepack/0.34.6-disable-page`
  pins the page text and `corpus/corepack/0.34.6-subcommands` stays
  `[xfail]` on the probe gate.
- fleet: not measured; no PATH tool prints this heading in the sweep
  pre-check (yarn, pnpm, npm, controls unchanged).

### S-214: a root sentence naming `'<tool> help <option>'` listings

- id: S-214
- looks like: |
      'git help -a' and 'git help -g' list available subcommands and some
      concept guides.
      use 'pnpm help -a' to list all commands
      For a short summary of all commands, run 'snap help --all'.
- tools: git, pnpm, snap
- handling: Fixed. A root text sentence that quotes one or two
  `'<tool> help <option>'` invocations and says they list subcommands or
  commands (the verb after the quote, or "summary of all commands, run"
  before it) opens those invocations as probes (docs/design.md section 6
  rule 2d, `listing_probe.rs`). The listing is read under the lead that it
  lists the tool's commands, and a column-0 line that only announces
  indented group headings (snap's "Commands can be classified as follows:")
  is dropped. The listed rows are appended to the root's own list; rows
  under a group heading naming interfaces, formats, protocols, guides or
  concepts are dropped. "See 'git help <command>'" and "see 'snap help
  --all'" do not match. `mandible git remote`, `stash`, `worktree` and
  `bundle` open their own pages; pnpm gains 25 commands and snap its 67.
  A first word that leads two or more `<word> <word>  description` rows of
  the listing becomes a node of its own (created when the listing has no
  row for it), each row its child with the row description (pnpm's `store`
  and `cache`); a single two-word row is not read.
  Fixtures: `corpus/git/2.43.0-commands`, `corpus/pnpm/11.22.0-commands`,
  `corpus/snap/2.77.1`.
- fleet: full-`PATH` sweeps of 2271 tools, 2026-10-11, zero losses: git gains
  124 subcommand nodes (22 -> 146) and pnpm 35 (18 -> 53, counting the
  children of its grouped `store` and `cache` commands). snap's 67 commands
  are pinned by `corpus/snap/2.77.1`; snap runs over the sweep's 10 s cap and
  is excluded from it.

### S-215: usage forms that each open with a different verb name that command's subcommands

- id: S-215
- looks like: |
      usage: git bisect start [--no-checkout] [<bad> [<good>...]]
         or: git bisect (good|bad) [<rev>...]
         or: git bisect run <cmd> [<arg>...]
- tools: git (bisect, bundle, commit-graph, reflog, remote, stash, worktree)
- handling: Fixed. In a labelled usage block, forms that open (after the
  command path they all share) with two or more distinct bare lowercase
  words, or a parenthesized alternation of them, name those words as
  subcommands (`usage_verbs.rs`). A word after a flag, a `<placeholder>`,
  an UPPERCASE word and a bracketed word (`[push`, `[show]`) are never
  verbs; a closed group of flags before the word (`[-v | --verbose] show`)
  is skipped. As in S-179 and S-211 the nodes are `invocation_attested`,
  listed and never probed. As in S-169 each node carries the forms that
  name it as its usage and the flags and operands those forms spell. When
  every usage form of the parent opens with a verb, a parent row with no
  description or values of its own that a verb node also carries lives only
  on that node (`git worktree`, `fragiso`, `linux-version`); otherwise the
  parent keeps everything it read from the same forms. Fixtures:
  `corpus/git/2.43.0-verbs`; `corpus/git-history/2.55.0` is the
  maintainer's man-page capture, rendered verbatim by design (the `-h`
  forms behind fixup, reword and split are not captured; the unit test
  `git_history_forms_give_three_verbs_with_choice_valued_flags` pins them).
  A form that does not name the node's own command (`git log -h` also
  prints `or: git show ...`) is another command's form, never a verb of
  this node (`git log`, `show`, `shortlog` fixtures in the same dir). Its
  operands are not this node's either (S-253).
- fleet: full-`PATH` sweep of 2271 tools, 2026-10-11, zero losses: fragiso
  gains 6 subcommands (0 -> 6) and 12 positionals (5 -> 17). The parent rule
  moved 2 tools on a full-`PATH` sweep of 2271 tools, 2026-10-12: the roots of
  fragiso (1 flag, 5 positionals) and linux-version (2 flags, 3 positionals)
  stop repeating rows their commands carry.

### S-216: flag spellings written with parenthesized alternatives

- id: S-216
- looks like: |
      [--term-(new|bad)=<term> --term-(old|good)=<term>]
      [(-m | --message) <message>]
      [--update-refs=(branches|head)]
- tools: git (bisect, stash, worktree)
- handling: Fixed. In a usage line, `--name-(a|b)rest` spells one flag per
  alternative; a parenthesized list of dash-led words with an optional
  `<placeholder>` is one flag with those spellings and that value; a value
  `=(a|b|c)` of literal words is one flag whose value text stays as printed,
  `(a|b|c)` (`usage_flag_alternation.rs`).
  Before, `--term- (new`, `--message` valued `)` and `--update-refs` valued
  `(branches` were fabricated. Fixture: `corpus/git/2.43.0-verbs`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-10-11, zero losses; the
  spellings it fixes sit on subcommand pages the root count does not show, so
  `corpus/git/2.43.0-verbs` pins them.

### S-217: a probe answer that refuses the probed word is not help for it

- id: S-217
- looks like: |
      git: 'citool' is not a git command. See 'git --help'.

      The most similar command is
      	difftool
- tools: git (citool, gui, gitk, and any listed command not installed here)
- handling: Fixed. When the first non-blank line of a subcommand's help
  answer names the probed word and says it is not a command (`is not a
  [word] command`, `unknown/unrecognized/invalid command`, `no such command`),
  the tool is refusing the word: the node reads as help that could not be read
  (`not_a_command.rs`, checked in `extract_node`). Before, the did-you-mean
  line became a fabricated child (`difftool`) that was then probed.
  Fixture: `corpus/git/2.43.0-verbs` (`git citool`, `git gui`).
- fleet: full-`PATH` sweep of 2271 tools, 2026-10-11, zero losses; the
  spellings it fixes sit on subcommand pages the root count does not show, so
  `corpus/git/2.43.0-verbs` pins them.

### S-218: a flag group nested in a usage flag, a pipeline, a flag owning a form's operand

- id: S-218
- looks like: |
      git worktree add [--lock [--reason <string>]] [(-b | -B) <new-branch>]
      git remote set-head <name> (-a | --auto | -d | --delete | <branch>)
      git remote add [--mirror=<fetch|push>] <name> <url>
      git remote set-url --add <name> <newurl>
      git log --pretty=short | git shortlog [<options>]
- tools: git (worktree, remote, reflog, stash, shortlog), dmsetup
- handling: Fixed (`usage_flag_forms.rs`, `usage_flag_alternation.rs`, `usage_segments`).
  A flag group that opens a nested group with a dash (`--lock [--reason <string>]`,
  `--all [--single-worktree] | <refs>`) is hoisted out as a flag of its own, not
  the first flag's value. A `(a | b | <operand>)` list with at least one flag reads
  its flags; `(-b | -B) <v>` gives each flag the value. A `<name|name>` placeholder
  keeps its `|`. A bare flag before `<name>` has no value when `<name>` is an
  operand of another form. After `X | <first word>` only the command after the
  pipe is read. Before, these gave `--lock` the value `--reason <string>`, lost
  `-a`, cut `<fetch|push>` at the bar, and gave shortlog `--pretty`.
  Fixture: `corpus/git/2.43.0-verbs`, `corpus/dmsetup/1.02.185`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-10-11, zero losses: scandeps
  gains `--xargs` (8 -> 9 flags). dmsetup is pinned by
  `corpus/dmsetup/1.02.185`.

### S-219: a lone long spelling that overruns its table's description column

- id: S-219
- looks like: |
      --[no-]ignore-unmatch exit with a zero status even if nothing matched
      --[no-]reject-shallow don't clone shallow repository
- tools: git (clone, rm, diff), capsh, clang, clang++, clang-18, clang++-18, clang-cpp-18, gpgparsemail, grub-install, grub-mknetdir, grub-mkrescue, grub-mkstandalone, gzip, gunzip, zcat, uncompress, llvm-cxxfilt-18, llvm-dlltool-18, llvm-dwarfutil-18, llvm-objdump-18, locale-gen, run-parts, rustdoc, tar
- handling: Fixed. S-193's agreeing-column split also applies to a row whose
  whole spec is one spelling: a spelling longer than the column leaves one
  space before the description, so the first word of the description (`don't`,
  `exit`, `Don't`) was read as the flag's value and the description lost.
  The one-token split needs the text after the column to open with a word
  that carries a lowercase letter and to hold no `, -` alias, so a value
  followed by a second spelling (`--skip-cleaning-files FILES, --skip-masking-files
  FILES`) stays one spec. Fixture: `corpus/git/2.43.0-rows`; `corpus/tar/1.35`
  re-blessed (`--exclude-caches-under` and `--exclude-tag-all` gain their
  descriptions and lose a fabricated value).
- fleet: full-PATH sweep (2270 tools matched), zero losses; the tools above moved (each read against
  its raw `--help`).

### S-220: a value spec nested more than one level deep

- id: S-220
- looks like: |
      --stat[=<width>[,<name-width>[,<count>]]]
      -s [[[[<domain>]:]<bus>]:][<slot>][.[<func>]]
- tools: git (diff), fzf-tmux, lspci, strace
- handling: Fixed. The nested-bracket matchers (S-119, S-174) now match by
  depth at any level, so a spec is kept as printed; S-119's own matcher
  refuses a content with a second `[` and leaves it to the depth matcher.
  The old S-119 reading dropped the last `]` of `--stat`, and the first-`]`
  reading cut `-p [WIDTH[%][,HEIGHT[%]]]` at `WIDTH[%`.
- fleet: full-PATH sweep, zero losses; the tools above moved.

### S-221: an all-caps word glued to one dash that its own description names

- id: S-221
- looks like: |
      -NUM                  shortcut for -C NUM
      -NUM                      same as --context=NUM
- tools: git (grep), grep, egrep, fgrep, rgrep
- handling: Fixed. A single-spelling row that is exactly `-RUN` (all caps,
  three or more letters) and whose description names `RUN` as a whole word is
  one single-dash spelling, not `-N` with the value `UM`. S-191 needed the
  word repeated as `=RUN` in the spec cell; the description naming it tells it
  from a short flag with a glued value (`-DNAME`). The run `NUM` itself needs
  no echo, `UM` being no placeholder: `git archive`'s
  `-NUM  set compression level` reads `-NUM` too.
- fleet: full-PATH sweep, zero losses; the four grep tools moved. `-NUM`
  rows appear in 6 of 2440 captured `--help` texts of PATH tools (2026-10-11):
  grep family, git grep, git archive.

### S-222: bare `(` and `)` rows in an option table

- id: S-222
- looks like: |
      --not
      (
      )
      -q, --[no-]quiet      indicate hit with exit status without output
- tools: git (grep)
- handling: Fixed. A lone `(` or `)` at the table's entry indent right after a
  flag row is a flag row with no dash, like the argfile `@` sigil. The `(` used
  to end the block and the `)` to open a group, so both rows vanished and the
  flags below them sat in a group named `)`.
- fleet: full-PATH sweep, zero losses; no other tool moved.

### S-223: a parenthesised value choice with text glued after it

- id: S-223
- looks like: |
      --[no-]chmod (+|-)x   override the executable bit of the listed files
- tools: git (add)
- handling: Fixed. A `|` inside an unclosed `(` is not an alias separator, and
  a parenthesised value with alphanumeric text glued after the `)` is one
  placeholder kept as printed (`(+|-)x`), where the `x` was dropped.
- fleet: full-PATH sweep, zero losses; no PATH tool moved.

### S-224: a punctuation short spelling beside its long spelling in an aligned column

- id: S-224
- looks like: |
      -%             --stateflags            Show some states on the title bar
      -_             --minibar               Show a feedback bar at the bottom
- tools: nano
- handling: Fixed. In an aligned spelling column (S-082) a short spelling of
  one punctuation character (`-%`, `-_`, and nano 8's `-!`, `-/`) is a
  spelling cell like any other, so it pairs with the long spelling beside it,
  as `-0, --zero` does. Before, the long spelling led the description.
  `is_flag_shaped` itself is unchanged. Fixture: `corpus/nano/7.2` and the
  synthetic `corpus/nano/7.2-punct` (nano 8's two added rows).
- fleet: full-PATH sweep (2270 matched), zero losses; nano, pico, rnano, editor and sensible-editor moved (the four rows above); read against `nano --help`.

### S-225: a value of two plain words in the spec cell

- id: S-225
- looks like: |
      --arg name value      set $name to the string value;
      --slurpfile name file set $name to an array of JSON values read
- tools: jq
- handling: Fixed. When the grammar reads the first word after the spellings
  as the value and leaves one more plain lowercase word unconsumed, the value
  is both words (`name value`), as caffeinate's `-w Process ID` already is
  (S-131). Before, the second word was dropped from the row altogether.
  Fixture: `corpus/jq/1.7`.
- fleet: full-PATH sweep, zero losses; jq, and the iptables/ip6tables/arptables/ebtables families moved (`--replace -R chain rulenum`, `-E old-chain new-chain`, `-P chain target`, `-D chain rulenum`), each read against its `--help`.

### S-226: a flag that opens a parenthesised group takes its value inside the group

- id: S-226
- looks like: |
      [(--trailer <token>[(=|:)<value>])...] [-S[<keyid>]] [--] [<pathspec>...]
- tools: git
- handling: Fixed. A usage word that opens a paren group and then spells a
  flag (`(--trailer`) is read as that flag, so the next word is its value and
  not an operand. `git commit` no longer shows a `token...` operand.
  Fixture: `corpus/git/2.43.0-operands`.
- fleet: a full-PATH sweep (2271 tools) lost no flags, subcommands or
  operands and moved no tool for this rule; `git commit` is reached only
  through its subcommand probe, which the sweep records do not list.

### S-227: a shell builtin's help writes its name twice

- id: S-227
- looks like: |
      cd: cd [-L|[-P [-e]]] [-@] [dir]
          Change the shell working directory.

          Change the current directory to DIR.
- tools: cd
- handling: Fixed. `NAME: NAME <synopsis>` is a usage line like `NAME: Usage:`
  (S-162): the first name is the label, the rest is the usage form, so `dir`
  is an operand. The paragraphs between it and the first section heading
  are the description, shown before the trailing `Exit Status` text; the
  paragraphs after the `Options:` block, up to the next heading, follow them
  in order, and a rescued wrapped paragraph that opens with its own heading
  (`Exit Status:`) is its own paragraph, not glued to the one before.
  Fixture: `corpus/cd/user` (the maintainer's capture).
- fleet: `cd` and the other builtin wrappers are absent from this box: the
  full-PATH sweep (2271 tools) moved none for this rule. Not measured on a
  distro that ships `/usr/bin/cd`.

### S-228: a usage form led by another command path of the same program

- id: S-228
- looks like: |
      usage: git log [<options>] [<revision-range>] [[--] <path>...]
         or: git show [<options>] <object>...
- tools: git
- handling: Fixed in the USAGE renderer. A form that opens with the program
  word the node's other forms write before its own name (`git`), yet names a
  different command path (`git show` under node `log`), is shown as printed
  instead of getting the node's name prefixed (`log git show ...`). A form
  with no leading program (`or: [<options>] <object>...`) still gets the
  node's name. Test: `a_form_led_by_another_command_path_is_not_prefixed_with_the_node`.
- fleet: render-only; the parsed tree and every sweep record are unchanged.

### S-229: an option table whose rows are wrapped in square brackets

- id: S-229
- looks like: |
      [-keystore <url>]           keystore location
      [-verbose[:suboptions]]     verbose output when signing/verifying.
- tools: jarsigner, c++filt, krb5-config, krb5-config.mit
- handling: Fixed. A table of at least two `[-x ...]` rows, each followed by
  a description gap, reads as the plain rows `-x ...  description`: the
  brackets only mark the option optional. A row whose bracket wraps onto the
  next line, a row with a single-space gap that lines up with the table's
  description column, a row with no description beside such a row, `[@file]`
  and a mistyped `]-r|--x]` opener are rows of the same table. A usage line
  (`[-a] [-b]`) has no description after its bracket and is untouched.
  Fixtures: `corpus/jarsigner/21.0.12`, `corpus/c++filt/2.42`,
  `corpus/krb5-config/1.20.1`.
- fleet: bracketed option rows with a description appear in 4 of 2440
  captured `--help` texts of PATH tools (2026-10-11): jarsigner (23 rows), c++filt (8),
  krb5-config (12), krb5-config.mit (12).

### S-230: a lower-case single-dash word glued to an optional value

- id: S-230
- looks like: |
      -verbose[:suboptions]     verbose output when signing/verifying.
- tools: jarsigner
- handling: Fixed. A single-dash word of three or more lower-case letters
  directly followed by `[:` or `[=` is one spelling with an optional value
  (`-verbose`, value `:suboptions`), not `-v` with the value
  `erbose[:suboptions]`. Fixture: `corpus/jarsigner/21.0.12`.
- fleet: see S-229; jarsigner is the only tool among the 2440 captured
  `--help` texts (2026-10-11) that prints this shape.

### S-231: a table named for a usage operand lists the values of that operand

- id: S-231
- looks like: |
      Usage: krb5-config [OPTIONS] [LIBRARIES]
          [--libs]          List libraries required to link [LIBRARIES]
      Libraries:
          krb5              Kerberos 5 application
- tools: krb5-config, krb5-config.mit
- handling: Fixed. A bare table whose heading equals a usage operand's name
  (case-insensitive) and that exactly one flag's description names as a
  whole word is that operand's choices, each row's text the choice's
  description. The flag keeps its description and carries no choices. The
  snapshot lists the choices under the operand, and the detail pane draws
  them under the operand in the same `values:` form a flag uses. Before, the
  names landed on `--libs` by the unproven-owner fallback with every
  description dropped.
  Fixture: `corpus/krb5-config/1.20.1`.
- fleet: only krb5-config and krb5-config.mit of 2440 captured `--help`
  texts of PATH tools (2026-10-11) print this shape.

### S-232: a labelled value list under a heading that names one flag

- id: S-232
- looks like: |
      Valid units for [-u] flag:
        Decimal prefix, bits per second:  bps, kbps, Mbps, Gbps
        Auto-scaled prefix: auto-binary-bits, auto-binary-bytes
- tools: speedtest
- handling: Fixed. When every line of the block is `Label: v1, v2, ...` and
  the heading names a flag that has no choices yet, every value of every line
  is a choice of that flag and the line's label is its description. Before,
  the last line alone reached the flag, and without its first value. A block
  with a line of another shape keeps the previous reading.
  Fixture: `corpus/speedtest/1.2.0.84`.
- fleet: 1 of 2440 captured `--help` texts of PATH tools (2026-10-11) prints a `Valid ... for
  [-x] flag:` heading with labelled lines (speedtest).

### S-233: an `=<empty>` enum row, and the descriptions of `=value` rows

- id: S-233
- looks like: |
      --profile-correlate=<value>   - Use debug info or binary file to correlate profiles.
        =<empty>                    -   No profile correlation
        =debug-info                 -   Use debug info to correlate
- tools: llc-18, lli-18, opt-18, bugpoint-18, llvm-profdata-18,
  llvm-remarkutil-18, llvm-sim-18, llvm-xray-18, llvm-ar-18
- handling: Fixed. A row the tool prints as `=<empty>` is a choice literally
  named `<empty>`, like its siblings, and each `=value  -  text` row keeps
  its text as the choice's description. Before, the `<empty>` row was joined
  to the flag's description and no sibling's text was kept.
  Fixtures: `corpus/llvm-profdata-18/18.1.3-empty-choice`,
  `corpus/llvm-profdata-18/18.1.3`, `corpus/llvm-ar-18/18.1.3`.
- fleet: 8 tools print `=<empty>`; every llvm tool with a cl::opt enum table
  moves (descriptions gained).

### S-234: `Possible values:` followed by `* name: text` bullets in a description

- id: S-234
- looks like: |
      --style <components>
          Configure which elements ... to display.

          Possible values:

            * default: enables recommended style components (default).
            * full: enables all available components.
- tools: batcat
- handling: Fixed. A description ending in `Possible values:` and then at
  least two `* name: text` (or `* name (text)`) bullets gives the flag those
  names as choices, each bullet's text the choice's description. A bullet's
  wrapped second line joins its text. The label and bullets leave the
  description, which keeps the text before them; the `values:` lines show
  them. A tail that is not wholly of this shape is left alone.
  Fixture: `corpus/batcat/0.24.0`.
- fleet: 1 of 2440 captured `--help` texts of PATH tools (2026-10-11) prints `Possible values:`
  with `*` bullets (batcat, two flags). The clap `- name: text` bullet form
  (cargo-generate-rpm's `--auto-req`) is a different shape, not read here.

### S-235: prose after the usage block and a blank line

- id: S-235
- looks like: |
      Usage: /usr/bin/automake [OPTION]... [Makefile]...

      Generate Makefile.in for configure from Makefile.am.

      Operation modes:
- tools: automake, jq, find, apt-get, rsync, sg_inq
- handling: Fixed. Plain column-0 paragraphs between the usage block and the
  first heading, flag row, indented line or column-gapped row join the root
  description (after the lead prose, before any word grid or trailer). A
  short unpunctuated line that labels an indented block (`General commands`)
  is not prose. Rows right under a bare `Usage:` label are not prose.
  Fixtures: `corpus/automake/1.16.5-prose`, `corpus/jq/1.7-prose`,
  `corpus/find/4.9.0-prose`.
- fleet: a full-PATH sweep (2271 tools) lost and gained no flag, subcommand
  or operand and moved no control. Replaying 2234 captured `--help` texts of PATH tools
  (2026-10-11) changed 566 root descriptions, all by added or reordered prose.

### S-236: an indented lead above a bare heading word

- id: S-236
- looks like: |
         xdg-open - opens a file or URL in the user's preferred
         application

      Synopsis

         xdg-open { file | URL }
- tools: xdg-open, gh, ping, tracepath
- handling: Fixed. A column-0 capitalised single word whose next line is
  indented (`Synopsis`, `Usage`, `USAGE`) is a heading, never the description;
  the indented paragraph that opens the document before it is the
  description. Fixture: `corpus/xdg-open/user` (the maintainer's capture).
- fleet: moved the root description of `xdg-open`, `gh`, `ping`, `tracepath`.

### S-237: `key=value` rows are description text

- id: S-237
- looks like: |
      jfr configure [option=value]* [event-setting=value]*

        option=value            The option value to modify.

      Options for default.jfc:

        gc=<off|normal|detailed|high|all>
- tools: jfr
- handling: Fixed (maintainer decision). The described rows of a
  `key=value` word the usage declares, and each heading with two or more
  `key=<placeholder>` rows, are printed in the node's description, in order
  after the existing text, as their source lines with their indentation, so
  the rule for lines indented deeper than their paragraph keeps each row's
  wrapped lines apart (design.md, "Within the prose tier"). The flush prose
  paragraph printed after those rows and the headed invocation blocks (`To run
  ...:`, `Example usage:`) after the placeholder block join them, in printed
  order. They are not operands or dashless flags (replaces S-202 and S-205).
  Fixture: `corpus/jfr/17.0.20-configure`.
- fleet: the corpus and a `--tools` pre-check over 1270 tools found no other
  tool with either shape; only `jfr configure` changes.

### S-238: a probe answer that is only the tool's error is not a page

- id: S-238
- looks like: |
      [ERR_PNPM_NO_IMPORTER_MANIFEST_FOUND] No package.json (or package.yaml, or package.json5) was found in "$PWD".
- tools: pnpm (start, test, exec)
- handling: Fixed (`error_only.rs`, checked in `extract_node`). A subcommand answer of
  one or two non-blank lines whose first word is `[ERR_...]`, `error:`, `Error:`,
  `ERROR:`, `fatal:` (any case form) or `ERR_...`, with no `usage` or option row, is the
  tool failing in a directory with no project, not help for the command. The node has no
  page of its own, as for S-217; `t` still shows what the tool printed. The root is
  exempt. Before, the error line was the node's verbatim page. No corpus fixture: the
  corpus tree holds the root only, so a sub-page is pinned by the unit test in `error_only.rs`.
- fleet: the full sweep records roots only and is unchanged; `pnpm exec`, `start` and `test`
  were found by running every pnpm command's `--help` (the other 40 print help); 48 short
  captured root texts and 27 short corpus captures hold no match.

### S-239: the first block of a table of invocation blocks is a command

- id: S-239
- looks like: |
      Tool for working with Flight Recorder files

       jfr print [--xml|--json]
                 [--events <filter>]
                 <file>
           Print contents of a recording file.

       jfr summary <file>
           Display general information about a recording file (.jfr)
- tools: jfr
- handling: Fixed. A line that leads `<tool> <word>`, whose block (the lead and
  the deeper lines under it) ends in a prose description, and that sits in a
  run of two or more such blocks with different words at the same indent, is a
  row of a command table and never the root usage (`usage_block_table.rs`).
  The table reader then names `print` like its siblings. The wrapped synopsis
  lines above the description (`[--events <filter>]`, `<file>`) are the node's
  usage, not its summary. Fixture: `corpus/jfr/17.0.20` (with `help-print.txt`).
- fleet: full-`PATH` sweep of 2271 tools, 2026-10-12: only `jfr` moves,
  gaining `print` (1 subcommand); its 5 flags and 1 operand move from the root
  to `print`.

### S-240: a usage program word that is a path to the tool is the tool

- id: S-240
- looks like: |
      Usage: /usr/bin/linux-version compare VERSION1 OP VERSION2
             /usr/bin/linux-version sort [--reverse] [VERSION1 VERSION2 ...]
             /usr/bin/linux-version list [--paths]
- tools: linux-version
- handling: Fixed. In the usage-verb rule (S-215) a form's program word may be
  the tool's name or a path whose last component is that name. `compare`,
  `sort` and `list` are then subcommands with their own usage, `--reverse`
  under `sort` and `--paths` under `list`. Every form opens with a verb, so
  the root keeps none of their rows (S-215). The numbered operands are S-241.
  Fixture: `corpus/linux-version/4.5ubuntu9`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-10-12: only linux-version
  moves, gaining its three commands.

### S-241: numbered upper-case operands of a usage-verb node

- id: S-241
- looks like: |
      Usage: linux-version compare VERSION1 OP VERSION2
             linux-version sort [--reverse] [VERSION1 VERSION2 ...]
- tools: linux-version
- handling: Fixed. The operand test wants letters only, so `VERSION1` was
  never read. After a usage-verb node's ordinary extraction, a word of two or
  more capitals plus digits is an operand when the same stem comes back with
  another number in that node's forms (`W0` alone, or a one-letter stem, is
  not). It is required outside brackets, optional inside, repeatable before
  `...`, and the node's operands follow the order the form prints them. The
  root is untouched. Fixture: `corpus/linux-version/4.5ubuntu9`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-10-12: only linux-version
  moves, gaining 2 flags (`--reverse`, `--paths`) and 5 operands under its
  three commands.

### S-242: a glued two-letter group in a block that spells every value after a space

- id: S-242
- looks like: |
      ssh-keygen -I certificate_identity -s ca_key [-hU] [-D pkcs11_provider]
- tools: ssh-keygen, iscsiadm, nfsidmap, preconv, ssh-agent
- handling: Fixed. `[-hU]` read as `-h` with the glued value `U`. A closed
  bracket group of two distinct characters is two switches when the usage
  block writes at least one flag value after a space, has no single-dash flag
  of two or more letters (`-it intable`, `-mdoc`, `-scd`), and neither member
  takes a value of its own elsewhere in the block (`jstatd` `[-nr]` beside
  `-n rminame`, `xxd` `[-ps]` beside `-s offset`). `psfxtable`, `sg_map`,
  `lessecho`, `mandoc`, `jstatd` and `xxd` keep their groups whole. Fixture:
  `corpus/ssh-keygen/audit-seed2`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-10-12: ssh-keygen, iscsiadm,
  nfsidmap, preconv and ssh-agent each gain one flag; no tool loses any.

### S-243: tab-described operation forms with setting rows

- id: S-243
- looks like: |
      ethtool [ FLAGS ] -s|--change DEVNAME<TAB>Change generic options
      <TAB><TAB>[ speed %d ]
      <TAB><TAB>[ duplex half|full ]
      ethtool [ FLAGS ] -Q|--per-queue DEVNAME<TAB>Apply per-queue command.
      The supported sub commands include --show-coalesce<TAB><TAB>[queue_mask %x] SUB_COMMAND
- tools: ethtool
- handling: Fixed. Three or more usage forms opening with the same command
  word and carrying a tab description make a table. Each operation flag
  (`-s|--change`) takes the text after the tab, then the rows under its form,
  as printed and in order. A flush-left wrapped description holding a tab
  continues the form above and does not end the usage block. Forms are cut
  before their description for operand and flag reading, and setting rows
  are not operands. Fixture: `corpus/ethtool/6.7`.
- fleet: only `ethtool` shows the shape in 3079 captures and the corpus.

### S-244: a flag followed by bracketed literal words

- id: S-244
- looks like: |
      [ --all-groups | --groups [eth-phy] [eth-mac] [eth-ctrl] [rmon] ]
- tools: ethtool
- handling: Fixed. Two or more bracketed lowercase words right after a usage
  flag are that flag's literal values, not a value name. Fixture:
  `corpus/ethtool/6.7`.
- fleet: see S-243.

### S-245: text glued after the value placeholder

- id: S-245
- looks like: |
      --filter <pattern>...           Includes all direct and indirect dependencies
      --filter <pattern>^...          Includes only the direct and indirect dependencies
      --with=<param>=<constraint>     Parameter constraints for filtering
- tools: pnpm, snap, dpkg, dpkg-query, dnsmasq, bugpoint, cargo-deb, clang, ionice, javac, javadoc, jdeps, jlink, jshell, llvm-jitlink, llvm-rtdyld, losetup, lspci, setpci, objcopy
- handling: Fixed. When the grammar reads a `<placeholder>` value and the
  same last token of the spec cell carries more text glued to it (not a
  separator or sentence mark), the whole printed token is the value
  (`<pattern>^...`, `<param>=<constraint>`). Before, the tail was dropped.
  Fixtures: `corpus/pnpm/11.22.0-install`, `corpus/snap/2.77.1-get-with`.
- fleet: full-PATH sweep (2271 matched), zero losses; 22 tools changed a value name only (the list above plus clang's four aliases), each read against its raw help: the value is the text as printed (`<macro>=<value>`, `<module>(,<module>)*`, `<package>...`).

### S-246: a `Valid <noun>:` line lists the values of the flag that points at it

- id: S-246
- looks like: |
      -f, --format=ARG   Output format (see below for valid formats)
      ...
       Valid output formats: human-readable (default), csv, tsv, json, jsonl, json-pretty
- tools: speedtest
- handling: Fixed. A line `Valid <words> <noun>: v1, v2, ...` outside any
  table gives its values, in order, as the choices of the one choice-less
  flag whose description says `valid <noun>`; a `(default)` note is that
  choice's description, parentheses kept as printed. The prose paragraph
  right after the line (same indent, up to a blank line) is appended to that
  flag's description. Zero or several such flags leave the line alone.
  Fixture: `corpus/speedtest/1.2.0.84`.
- fleet: full-PATH sweep (2271 matched), zero losses; only speedtest moved (`-f` gains six choices), read against its `--help`.

### S-247: `Possible values:` with `- name: text` bullets

- id: S-247
- looks like: |
      --auto-req <AUTO_REQ>
          Possible values:
          - auto:       Use the preferred automatic dependency process.
          - disabled:   Disable the discovery of dependencies. [alias: no]
          [default: auto]
- tools: cargo-generate-rpm
- handling: Fixed. S-234's bullet list also reads `-` bullets (and a `/` in a
  name). Each bullet is a choice with its text; a closing `[default: x]`
  note stays in the flag's description. Fixture:
  `corpus/cargo-generate-rpm/0.16.0`.
- fleet: full-PATH sweep (2271 matched), zero losses; only cargo-generate-rpm moved (`--auto-req`), read against its `--help`.

### S-248: a nested bracket row under a bracket row

- id: S-248
- looks like: |
      [-addprovider <name>        add security provider by name (e.g. SunPKCS11)
        [-providerArg <arg>]] ... configure argument for -addprovider
- tools: jarsigner
- handling: Fixed. A bracket row that opens a group it does not close, followed
  by a deeper line that opens with `[-flag` and closes the group, is two rows:
  the outer flag and the nested flag, each with its own description. The
  trailing `...` repeat marker is not kept. Fixture: `corpus/jarsigner/21.0.12`.
- fleet: full-PATH sweep (2271 matched), zero losses; only jarsigner moved (+2 flags), read against its `--help`.

### S-249: a colon heading word is the root description

- id: S-249
- looks like: |
      Usage: gcc [options] file...
      Options:
        -pass-exit-codes         Exit with highest error code from a phase.
- tools: gcc, g++, cpp, as, ld, cache_check, thin_check, era_check, insmod, modprobe, piconv, lxc, runc, javac, xtables-nft-multi
- handling: Fixed. A column-0 label of at most four alphabetic words ending in a
  colon (`Options:`, `Commands are:`, `where possible options include:`) whose
  next non-blank line is indented labels the block below it. At either edge of
  the description it is not description text: the description is the prose
  between the labels, or none. A label amid prose, a sentence lead-in, an
  identifier (`armelf_linux_eabi:`) and a line with a number are left alone. The
  S-164 guard is untouched: a heading that is not generic (`Management Options`,
  `Common options`, `Box options`) still renders as its flags' group label,
  now that the description no longer spends it. Fixtures:
  `corpus/cache_restore/audit-seed2-heading`, `corpus/piconv/5.38.2`.
- fleet: replaying 2234 captured `--help` texts of PATH tools (2026-10-11) changed 167 root
  descriptions, each only by losing label lines (74 `Options:`, 50 `stdout:`,
  11 `options:`, 4 `NAME:`, 3 `Description:`, 27 other labels); none gained
  text. The 50 `stdout:` lines are the capture file's own section marker, so a
  live run moves about 117 tools. Command-list labels (`Commands are:`, `Supported commands are:`) and
  `Where:` have no group to render as.

### S-250: a bare version line leads the description

- id: S-250
- looks like: |
      Version 11.22.0
      Usage: pnpm store <command>

      Reads and performs actions on pnpm store that is on the current filesystem.
- tools: pnpm (and its subcommand pages), pnpx, pnx, pn
- handling: Fixed. A description whose first paragraph is a single `Version
  <number>` line and which has more text behind it prints that text first and
  the version line after it, as its last paragraph. Nothing is dropped. A
  description that is only the version line is left alone. The clap
  `name 1.2.3` banner (S-068) is unchanged. Fixtures: `corpus/pnpm/11.22.0`,
  `corpus/pnpm/11.22.0-commands`, `corpus/pnpm/11.22.0-banner`.
- fleet: replaying 2233 captured `--help` texts of PATH tools (2026-10-11) changed the root description
  of four tools (pnpm, pn, pnpx, pnx), each only by moving the version line;
  no other capture opens with such a line.

### S-251: `$ command` example blocks are description text

- id: S-251
- looks like: |
      Usage:
        snap get [get-OPTIONS] <snap> [<key>...]

      The get command prints configuration options for the provided snap.

      $ snap get snap-name username
      frank
- tools: snap (the `get` page)
- handling: Fixed. After the usage block, a paragraph that opens on a `$ command`
  line is an example: the command and the output lines under it stay in the
  description, the output set in under the command, and a one-line sentence
  ending in a colon right before such a paragraph is prose, not a heading. The
  output lines are never entities, even when they hold columns (`Key  Value`).
  Fixture: `corpus/snap/2.77.1-get`.
- fleet: none of 2233 captured root texts of PATH tools (2026-10-11) holds such a block; the shape
  occurs on subcommand pages, which the root sweep does not read (the corpus
  holds one, `snap get`).

### S-252: every usage form opens with another program's name

- id: S-252
- looks like: |
      USAGE:
          bpftrace [options] filename
          bpftrace [options] - <stdin input>
- tools: tcpretrans.bt and the other `*.bt` wrapper scripts, unified-monitoring-agent-gem, egrep, vi, view, ex, update-grub, pnpx, bzless, slogin, domainname
- handling: Fixed in the USAGE renderer and in the usage scan. When no form names the node and every form opens with the same lowercase program word, the forms are shown as printed with no name prefix, and nothing in them is accented. The rule reads only the forms, so it never names a tool. The usage scan stored the first form under a bare `Usage:` label with its indentation stripped and later forms with theirs, so forms 2 and up rendered four columns deeper; it now keeps the indentation on all of them. Tests: `forms_sharing_a_foreign_program_word_are_shown_as_printed`, `first_form_under_a_bare_label_keeps_its_indentation`.
- fleet: replaying 2324 PATH tools (2026-10-18) changed the USAGE text of 155 tools, each only by losing the prefixed node name; no other token moved. 42 tools had forms 2 and up move left by 2 or 4 columns (39 `*.bt` scripts, unified-monitoring-agent-gem, streamzip, llvm-jitlink-executor-18). Seven corpus snapshots changed by one leading indent on the first usage line. The coverage sweep-diff reported no flag, subcommand or positional change.

### S-253: a value written only as alternatives

- id: S-253
- looks like: |
      -a, --activate y|n|ay                            vgchange
      --compress-debug-sections=[none|zlib|zlib-gnu|zlib-gabi|zstd]   ld
      --elf-stt-common=[no|yes] (default: no)          as
      apt-mark [options] {auto|manual} pkg1 [pkg2 ...]
- tools: sg_inq, vgchange, ld, as, lto-dump, pkg-config, speedtest, awk,
  setterm, rustfmt, systemd-creds, hostnamectl, unshare, tail, od, size and
  the rest of 93 tools on a full-`PATH` sweep; apt-mark and cache_repair for
  the braced operand. The `{…}` mark also reaches every flag that already
  had choices and no name (lvcreate, pvscan, vgck, ssh-keygen, tcpdump,
  ethtool, icupkg)
- handling: Fixed. A value spec of two or more words joined by `|`, each
  lowercase letters and digits with `-` and `_` inside, bare or wrapped once
  in `{}` or `[]`, is the entity's `choices` and its `value_name` is dropped
  (`mandible_core::alternation`, run by `merge_nodes` on every node, so
  every tier gets it). A capitalised word (`VG|Tag`, `PID|pattern`) is a
  placeholder and stays as written; `<a|b>` is S-155's. A positional counts
  only when its name is braced (`{auto|manual}`, S-153): a bare
  `device|mountpoint` operand names kinds of argument, and keeps its name.
  The page draws a muted `{…}` where the name would be, inside the optional
  value's brackets when it has them (`--sort-common[={…}]`), and lists the
  values once on the `values:` line. A row with no description carries that
  line in its own description column. A value name the tool wrote
  (`--color=WHEN`) is kept. Wide-mode search also matches the choice names.
  Fixtures: `corpus/sg_inq/audit-seed8`, `corpus/vgchange/2.03.16`,
  `corpus/ld/2.42`, `corpus/as/2.42`, `corpus/apt-mark/2.8.3`.
- fleet: replaying 2271 `PATH` tools (2026-11-02) moves a value
  spec from `value_name` into `choices` on 181 flags of 93 tools, with 0 flag,
  0 subcommand and 0 positional losses and no status change. 41 of 266 corpus
  fixtures change their rendered page. The sweep does not count the flags
  that already carried choices and no name, which only change in display.

### S-254: a leading `[!]` marks an invertible flag row; heads written long first

- id: S-254
- looks like: |
      [!] --protocol	-p proto	protocol: by number or name, eg. `tcp'
      [!] --version	-V		print package version.
      --append  -A chain		Append to chain
      --delete-chain
                -X [chain]		Delete a user-defined chain
- tools: iptables, iptables-legacy, iptables-nft, iptables-translate, ip6tables, ip6tables-legacy, ip6tables-nft, ip6tables-translate, arptables, arptables-nft
- handling: Fixed. A flag row led by `[!]` is read as an ordinary row, and every
  spelling it names gets the `!` negation form (`Spelling::negation`): the tool
  takes a `!` typed before the flag to invert the test. The page draws `[!]`
  once before the spellings, in the muted colour, as the tool wrote it. The
  marker adds no spelling and no search form. Fixture:
  `corpus/ip6tables-translate/1.8.10`.
  Long-first heads: in a block where at least three rows, and half of the dash-led
  rows, open with a lone `--long` and a one-letter `-X` after a gap, that gap is
  an alias separator and the description gap is the next one, or none. Such a
  row is one flag with both spellings and one value. A lone `--long` row
  followed by a deeper row that starts with `-X` is the same head wrapped onto
  two lines and is joined. A value's continuation words after its first
  (`chain [rulenum]`, `PKTS BYTES`, `input name[+]`) stay with the value, as
  S-225 keeps `name value`. A tab between spellings separates them like a space.
  Fixture: `corpus/ip6tables-translate/1.8.10`.
- fleet: full-PATH sweep (2271 tools, 2026-11-02), zero flag, subcommand or positional losses; 10 tools gained 16 flags (the iptables, ip6tables and arptables families), each read against its `--help`. Also moved: ebtables and ebtables-nft (the `:` separator dropped from three descriptions), innotop (`--[no]color -C` is one flag), install-info and ginstall-info (`--section R SEC` keeps `SEC`), pygmentize (`-H NAME TYPE` keeps `TYPE`), mdmon (the `:` separator dropped from four descriptions). Every `[!]` marker drawn comes from a row the tool led with `[!]`; a `[!]` written after the alias (ebtables) is left as read.

### S-255: usage-line operand forms the reader skipped

- id: S-255
- looks like: |
      /usr/sbin/update-ca-certificates: [--verbose] [--fresh]
      xfs_fsr [-d] [-v] [-g] xfsdev | dir | file ...
      usage: git log [<options>] [<revision-range>] [[--] <path>...]
         or: git show [<options>] <object>...
      usage: /usr/sbin/mount.fuse type#[source] destination [-t type] [-o opt[,opts...]]
- tools: update-ca-certificates, xfs_fsr, git (log), mount.fuse, mount.fuse3, mount.nfs, mount.nfs4, debconf-copydb, chmod, msgexec, msgfilter, sotruss
- handling: Fixed, seven readings. (1) A line that is the tool's name or a path ending in it, a colon, and bracketed flags only is a usage form; the colon is dropped from the stored form, and an error line (`x: invalid option -- 'q'`) never matches. (2) In the per-form reading, two or more operand words joined by `|` and closed by a bare `...` are one repeatable operand named as written (`xfsdev | dir | file`). (3) When the first form names the node and a later form opens with the same program word and another command word, an operand only that later form names is dropped from the node; every form stays in the usage text. (4) On a root node with one form, no subcommands and no other operand, two or more bare lowercase words straight after the program followed only by bracketed flag groups are required operands named as written. (5) An ALL-CAPS operand with a repeat group glued to it (`MODE[,MODE]...`) is one repeatable operand named as written. (6) A hyphenated ALL-CAPS word ending in an option word (`COMMAND-OPTION`, `EXECUTABLE-OPTION...`) is an operand when its stem is a word of the same line ahead of it; `SHORT-OPTION` with no such stem stays refused. (7) An operand that ends every usage form and is listed ahead of operands only a later form adds (`FILE...` after `MODE` and `OCTAL-MODE`) is listed after them, when every listed operand is named by a usage line. Fixtures: `corpus/update-ca-certificates/audit-seed8`, `corpus/xfs_fsr/audit-seed8`, `corpus/git/2.43.0-log`, `corpus/mount.fuse/audit-seed8`, `corpus/chmod/audit-seed`, `corpus/msgexec/audit-seed`, `corpus/sotruss/audit-seed`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-11-02, against the build before the change: update-ca-certificates went from no tier to ok with 2 flags; xfs_fsr gained 1 positional; 5 tools gained 2 positionals by reading (4), each read against its raw help; reading (3) changed only the git pages in the corpus. Readings (5) to (7), sweep of 2271 tools, 2026-11-05: chmod, msgexec, msgfilter (`FILTER-OPTION`) and sotruss each gained one operand, chmod listing `MODE[,MODE]...`, `OCTAL-MODE`, `FILE...`; no other tool's operands changed.

### S-256: the `--help` answer quotes the invocation that prints help

- id: S-256
- looks like: |
      Option "--help" is unknown, try "tc -help".
- tools: tc, genl, rtmon
- handling: Fixed in the probe policy (design.md section 6 rule 2e), not in the text parser. When the answer parsed to nothing, is a man page, or confesses an incomplete page that rule 2b did not expand, a quoted invocation that opens with the tool's own name is run if every later word is `--help`, `-help`, `-h`, `help`, `all` directly after `--help`, a command the same text lists, or the node's own path, with at least one help word. At most two are run per node, none recursively, and the answer is kept only if it is help. A listed program is never sent anything but `--help`. Fixtures: `corpus/genl/audit-seed`, plus `corpus/tc/audit-seed` and `corpus/rtmon/audit-seed` (its family list is read as values, S-258). Tests in `help_text/hint.rs`.
- fleet: sweeping 2325 PATH tools (2026-11-02) ran the rule on 3 (tc, genl, rtmon: `-help`, `-help`, `help`), each kept. Sweep-diff against the previous sweep: those 3 went from verbatim to low-confidence with 24 flags and 5 operands gained; no other tool changed status, flags, commands or operands, and no corpus snapshot outside the new fixtures moved.

### S-257: flag-row spellings split across a leader, a pipe or a repeat; labels with overstrike

- id: S-257
- looks like: |
      -a  ........  --search-skip-screen
                      Search skips current screen.
      OPTIONS := { -nm | -nam[es] | -c[olor] }
      -l <script> [args...] Execute Lua <script> (with optional args)
- tools: less, tc, nvim
- handling: Fixed, five readings. (1) A row of dash-led spellings, a dots-only leader set off by two spaces each side, then more dash-led spellings is one alias run; the leader is the separator only between spellings, and the description is the next line. (2) A lower-case run of two or more letters followed by ` | -` and a letter is one single-dash spelling of a `|` alias run, never a short flag with a glued value (`-nm | -nam[es]`). (3) In a usage line, a synopsis-only short flag with a lower-case tail of three or more letters is one single-dash word when the document spells three or more options as abbreviated single-dash words (`-V[ersion]`), even if it is written once (`[-force]`). A bracketed word ending in an ellipsis after a value (`<script> [args...]`) is part of the value, so the one-space description gap falls after it. (4) A lone long spelling (`--mouse`, `--rscroll=C`) set shallower than the description line above it, with a deeper description line below, is a row of its own, not a continuation of the row above. (5) Underline overstrike (`_\bX`) is resolved over the page before any row is split, so a glued underlined placeholder (`-<flag>`, `--<name>`) never reaches a spelling as `-_`; `-<flag>` reads as the spelling `-<` with value `flag>`, as `last`'s `-<number>` does (a glued required value has no field yet), and the `--<name>` row is not read as a flag. Bold heading overstrike is left as written, since resolved headings turn key tables into commands; value names and groups that still carry it are resolved after the parse. Fixtures: `corpus/less/590`, `corpus/tc/audit-seed`, `corpus/nvim/0.9.5`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-11-02, against the build before the change: zero flag, subcommand or positional losses and no status change; 10 tools changed, each read against its rendered page. less, pager and zstdless gained the 45 long names beside their short ones and 13 long-only flags (`--mouse`, `--wheel-lines=N`), with value names free of overstrike; tc and bridge keep `-nm`, `-force` and `-batch` whole instead of `-n`, `-f`, `-b` plus a fabricated value; java joins `-dsa` and `-esa` with their long spellings; nvim `-l` and dpkg-deb `-I`/`-f` keep the trailing `[args...]`-style group in the value.

### S-258: a production lists the commands; a command prints its page as `<command> help`

- id: S-258
- looks like: |
      Usage: ip [ OPTIONS ] OBJECT { COMMAND | help }
      where  OBJECT := { address | addrlabel | amt | fou | help | ila | link | xfrm }
             OPTIONS := { -V[ersion] | -f[amily] { inet | inet6 | mpls | bridge | link } |
- tools: ip, tc, bridge, devlink, rdma, dcb, vdpa, genl (commands); rtmon, ip (flag values); ip macsec, ip l2tp (legends)
- handling: Fixed, three parts. (1) When a usage form puts a name in its command position (the first operand after bracketed option groups, followed by `{..}`, `[..]` or `help`) and a `NAME := { a | b | ... }` production lists command-shaped lowercase words joined by `|`, those words are the node's commands in the production's order, with no description, and the name is not an operand. A list with no `|` (genl's `{ ctrl etc }`), a nested group, or a capitalised member is not read; `help` is dropped when the slot already shows it. Fixtures: `corpus/ip/6.1.0-objects`, `corpus/tc/audit-seed-objects`; `corpus/genl/audit-seed-objects` stays xfail, since no rule can take `ctrl` without inventing an `etc` command. (2) Inside a production, a flag followed by a braced list of lowercase alternatives has that list as its values (S-253), so `-f[amily] { inet | inet6 | link | help } |` is one flag with choices. Fixture: `corpus/rtmon/audit-seed`. (3) A command made by (1) is probed with `<command> --help` like any listed command; when that gave nothing, and the usage form shows `help` as an alternative in the slot after the placeholder, mandible runs `<command> help` once (design.md section 6 rule 2f). (4) On a command page, rows that repeat the program and the node's own word (`ip link delete ...`) read as a command named after the node; its verbs replace it, so no command `link` sits under `ip link` and none is probed. The page header names the argv without repeating the node's path. Tests in `help_text/help_slot.rs`, `help_text/sections/production_commands.rs` and `help_text/sections/foreign_form.rs`. (4) A labelled usage block continues past a blank line when the next line opens with the first form's program and command word (`ip link add ...`, blank, `ip link set ...`). The forms are read as verb forms (S-215): a verb may be a braced alternation (`ip route { add | del }`), flag groups before the command path (`ip [-all] netns delete`) are skipped, a verb a table already named takes its form, flags and operands, and when every other form is only a dispatch form (`ip ioam { COMMAND | help }`) the parent drops the rows its verbs carry and the bare lowercase keywords of their forms. An undescribed operand spelled like a command a form named is dropped (`tc qdisc { show | list }`). Fixture: `corpus/ip/6.1.0-link`. (5) On a command page, `NAME := text` lines after `where` or `Where:` are legends: each describes the placeholder it names, without the `:=`; a name the usage forms or another legend use becomes an operand when it was not one; a `{ a | b }` list of plain lowercase words is the operand's values; legend operands follow the others, in legend order. A legend whose text is a dash-led list is an option production, not a legend. A legend name may hold hyphens between words (`SCOPE-ID`, `CONFFLAG-LIST`); the usage forms' command slot still takes none. Fixture: `corpus/ip/6.1.0-address`. An operand with no legend that every verb carries still moves to the verbs (4). Fixtures: `corpus/ip/6.1.0-macsec`, `corpus/ip/6.1.0-l2tp`. (6) The verb reading (4) applies once more inside a verb: when every form of a verb continues with one of a few fixed words (`ip l2tp del tunnel ...`, `ip l2tp del session ...`), those words are its commands, each with its form, and the verb drops the operands they carry. (7) A form whose verb is optional, `bridge fdb [ show [ br BRDEV ] ... ]`, names that verb when it is the only form without one; a bracket holding the one word (`git remote [show] <x>`) or alternatives (`tc qdisc [ add | del | show ]`) names none. Fixture: `corpus/bridge/6.1.0-fdb`. (8) In a production row, a new dash word separates flags even where the author left out the `|` (`-v[erbose] -s[tatistics] -[he]x`), `-[he]x` is one spelling named as written, a braced list of dash words with the value after it (`-nm | -nam[es] | { -cf | -conf } path`) is one flag with those aliases, and a lone closing brace after a flag is the production's own. Fixtures: `corpus/devlink/audit-seed`, `corpus/tc/audit-seed`. (9) `help` in the slot after the command name (`OBJECT [help]`) is the help word, not an operand; `corpus/genl/audit-seed-objects` asserts it and stays xfail for the `{ ctrl etc }` list.
- fleet: replaying 2271 PATH tools (2026-11-02), (1) fired on 7: ip +31 commands, devlink +10, tc +7, dcb +6, bridge +5, rdma +5, vdpa +2, each with its `OBJECT` operand removed and no other flag, command or operand lost or gained; the other tools whose pages carry `:=` (ss, delv, mariadb-admin, whiptail) did not change. (2) changed the `-f[amily]` value of ip and rtmon. Opening each of the 66 commands live ran (3) on ip (30 commands, 29 kept), tc (7, 7) and bridge (5, 5); devlink, rdma, dcb and vdpa answered `--help` themselves. (4) changes no root page: a replay of 2271 PATH tools (2026-11-04) shows the same 7 tools and 8 field-level changes as (1) and (2), with 0 flag, command or status losses; its effect is on command pages (`ip link`, `ip netns`, `ip route`, `bridge fdb`, `tc qdisc`), read on the rendered screens, and in `pip3 config`, whose usage now shows all six forms. A replay of 2271 PATH tools (2026-11-05) against main shows 0 flag, subcommand or status-by-loss changes: 8 tools lost the `OBJECT` operand (commands instead) and `genl` its `help` operand; devlink gained 6 flags and rdma 4 (the option production split), tc 1 (`-cf, -conf`) and sqlite3 1 (`-[no]header`); devlink and rdma read ok -> low-confidence because their flags no longer carry the production text as a description (0% described, as ip and tc). Every command page of ip, tc, bridge, devlink, dcb, rdma, vdpa, genl and rtmon was opened before and after: 203 pages after, 170 before; 32 ip, 7 tc, 2 bridge, 1 devlink, 1 rdma and 1 genl page changed and 30 ip, 2 tc and 1 bridge page appeared, each read; operands only a verb's own forms carry moved to the verb, legend operands stay on the page above. Hyphenated legend names (2026-12-20, 2311 tools): only `ip address` (+5 operands), `ip mptcp` (+3) and `ip xfrm` (`XFRM-OBJECT` described) changed across 66 command pages, read on both builds; 34 verb pages unchanged.

### S-259: a legend names a value placeholder several flags share

- id: S-259
- looks like: |
      -b, --body-numbering=STYLE      use STYLE for numbering body lines
      -f, --footer-numbering=STYLE    use STYLE for numbering footer lines
      STYLE is one of:
        a      number all lines
        t      number only nonempty lines

      --foreground default|<color>  set foreground color
      --hbcolor [bright] <color>    set half-bright text color
              <color>: black blue cyan green grey magenta red white yellow
- tools: nl, numfmt, od, setterm
- handling: Fixed, one rule for two shapes. A `NAME is one of:` block gives its values, with their descriptions, to every flag whose value names NAME, not only the first; a flag found by its own `--name` in the heading keeps the block to itself. A flag description that ends in a `<name>: a b c` legend of three or more plain lowercase words gives the legend up, and the words become the values of every flag whose value names `<name>`, the plain words of an `a|<name>` value listed ahead of them; a flag that already lists values keeps them. Fixtures: `corpus/nl/9.4`, `corpus/setterm/audit-seed`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-11-05, against the build before the change: zero losses and no status change; 4 tools changed, each read on its rendered page: nl `-f` and `-h` gained the four `STYLE` values with their descriptions, numfmt `--to` the `UNIT` values `--from` already had, od `-N`, `-S` and `-w` the `BYTES` suffix values `-j` already had, setterm `--foreground`, `--background`, `--ulcolor` and `--hbcolor` the colours (and `default`).

### S-260: a bracketed value followed by an angle placeholder

- id: S-260
- looks like: |
      --ulcolor [bright] <color>    set underlined text color
- tools: setterm
- handling: Fixed. A bracketed value, one space, then an angle placeholder that ends the spec stay together as the flag's required value, `[bright] <color>`, as written; before, the placeholder was left out. Fixture: `corpus/setterm/audit-seed`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-11-05: only setterm changed (`--ulcolor` and `--hbcolor` read `[bright] <color>`).

### S-261: flag spellings and values written as the tool writes them

- id: S-261
- looks like: |
      -D<name>=<value>
      -verbose:[class|module|gc|jni]
      -cp <class search path>
      -classpath <class search path>
      --class-path <class search path>
              A : separated list of directories
      --proto  -p [!] proto         : protocol
      --change-counters -C chain
                [rulenum] pcnt bcnt : change counters
- tools: java, dpkg-deb, nvim, less, ebtables, dpkg, dpkg-statoverride, as, git, lto-dump, rmiregistry, sginfo, wpa_cli, vim.basic, jpackage, javadoc, pygettext3
- handling: Fixed, eight readings. (1) A required value that follows its last spelling with no space and opens with `<`, `#` or `:` is glued: `Entity::optional_join` is `Glued` and the page draws no space (`-Z<type>`, `-z#`, `+<cmd>`); the spelling it follows is drawn last (`-c, +<cmd>`). `<name>=<value>` is one value. `--buffers=[N]` records `EqualsThenBracket` and draws as written. (2) A lower-case word of three or more letters with a `:` straight after it is the spelling, and the `:` and what follows are its glued value (`-splash:<imagepath>`, `-verbose:[class|gc]`); a word of two or more letters with `[:` after it is the spelling with an optional glued value (`-ea[:<class>]`). (3) A lower-case run followed by a spaced `<value>` is the whole spelling, since a flag takes one value (`-cp <path>`). (4) After two shorts, a lower-case word of three or more letters is the next alias (`-? -h -help`). (5) An `@` between name characters is part of a long name (`--disable-@files`). (6) Spelling-only lines at one indent stacked above one deeper description are one alias run, as are `@argument files` over its description, read as the argfile row, and a lone short over one `--long` with the description straight below (`-X filename` over `--no-docstrings=filename`), whether or not the letter occurs in the long name. (7) A prose line ending in a comma with a dash-led line at its indent after it is description, not a group label. (8) A `[!]` after the spellings is the `!` negation of S-254; the value words of a head wrapped onto two lines stay with the value when a ` : ` follows them, and a dash-and-angle placeholder row (`-<flag>`) under a commands heading is a key, not a flag. Those value words are never a sentence start: a continuation that opens with a capitalised word (`A : separated list`) is the description, and the ` : ` stays in it. A value of up to three extra words needs a description after it; a row with none keeps one extra word, since the words may be the description (`-h print this message`). A `:<name2>` or `:...` run glued to a `<value>` stays in it (`-noqualifier <name1>:<name2>:...`). Fixtures: `corpus/java/audit-seed`, `corpus/dpkg-deb/audit-seed`, `corpus/ebtables/1.8.10`, `corpus/nvim/0.9.5`, `corpus/less/590`, `corpus/jcmd/audit-seed`, `corpus/xfs_estimate/audit-seed`, `corpus/lvmdump/audit-seed`, `corpus/pslog/audit-seed`, `corpus/jpackage/audit-seed`, `corpus/javadoc/audit-seed`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-11-05, against the build before the change: no status change and no subcommand or positional change; 39 tools changed. Flag counts fell on 8 tools, each an alias fold or a removed key row: pygettext3 and pygettext3.12 (15 each, `-a` over `--extract-all` read as one flag), java (4), containerd-shim-runc-v2 (`-v`, `-version`), llvm-readtapi-18 (`-a` was cut from `-arch`), and less, pager and zstdless (`-<flag>`, the in-pager key). The other tools moved only in value names and joins, among them dpkg, git (`-c <name>=<value>`), clang (`-idirafter <dir>` and 12 more), gcc-family and javadoc rows, jmap and javac (`-clstats`, `-implicit` whole instead of `-c`, `-i`), and ebtables (the `[!]` rows). Re-swept 2026-11-05 with the value join recorded on both sides: the same 39 flag losses and no others; 87 tools moved in value name or join, each entity checked against its raw help (glued `-I<dir>`, `--x=[N]`, spaced `-idirafter <dir>` newly carrying its value); multi-word values appear only on ebtables and javadoc `-sourcetab <tab length>`; a description opening `A :` is kept whole.

### S-262: a flag row whose description follows its spelling after one space

- id: S-262
- looks like: |
      -h print this message
      -c if running clvmd, gather cluster data as well
      -I SECS issue a FibreChannel LIP reset
      -b blocksize (fundamental filesystem blocksize)
      -h long -- print more options
- tools: lvmdump, xfs_estimate, jcmd, pslog, iscsi_discovery, getpcaps, arptables, arptables-nft, dpkg-source, nsenter, strace, rustdoc, ffmpeg, tar, lsof, python3, python3.11, python3.12, fail2ban-python, rescan-scsi-bus.sh, screen
- handling: Fixed. A row with no column gap and a plain lowercase word after the spelling, followed by two or more words, takes the words as the description and records no value. A capitalised sentence after a lowercase value keeps the value (`--state-dir bar Set the state directory`). A single-dash long row does the same (`-Logfile file Set logfile name.`, `corpus/screen/4.09.01`). An all-caps value keeps its value and takes a lowercase sentence as the description. A value followed by a parenthesised remark or by `--` keeps the value and takes the rest as the description. The usage line still decides first, where it names the value (S-176). Padding after the last word of a row is no column gap. Fixtures: `corpus/lvmdump/audit-seed`, `corpus/xfs_estimate/audit-seed`, `corpus/jcmd/audit-seed`, `corpus/pslog/audit-seed`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-11-09, against the build before the change: no flag, subcommand or positional count changed; lvmdump, pslog, xfs_estimate and iscsi_discovery moved from low-confidence to ok; 22 tools changed a description, value name or join, each entity read against its raw help. Dropped description text came back on arptables, arptables-nft, dpkg-source, getpcaps, nsenter, strace, rustdoc, ffmpeg (`-h long`), tar, lsof and the `-c`, `-m`, `-W`, `-X` rows of python3, python3.11, python3.12 and fail2ban-python.

### S-263: the colon after a row's spelling is not a value

- id: S-263
- looks like: |
      -n: dry run    -- no keys are actually copied
      --alltargets:    same as -a
      --hosts=LIST:    Scan only host(s) in LIST
      --sync/nosync:   Issue a sync / no sync
- tools: ssh-copy-id, rescan-scsi-bus.sh, pngfix
- handling: Fixed. A colon that ends the first token of a flag row, or the whole spelling run, ends the spelling and is never a value. `--sync/nosync` reads as `--sync, --nosync`. Flush-left `--name:` rows are flags, so they are not repeated in the root description. Fixtures: `corpus/ssh-copy-id/audit-seed`, `corpus/rescan-scsi-bus.sh/audit-seed`.
- fleet: same sweep: ssh-copy-id and rescan-scsi-bus.sh lost the `:` value on every row (rescan gained `--sync, --nosync` for `--sync`), rescan-scsi-bus.sh no longer repeats its rows in the description, and pngfix `--strip` carries its seven choices.

### S-264: a table of short, long and value cells with a repeated value and a later usage form

- id: S-264
- looks like: |
      -s foo, --src-dir  foo  Set the src dir
      -d[n], --debug=[n]      Set the Debug level to N.
      Usage: ucf  -p  destination
           -p,     --purge         Remove any reference
- tools: ucf, ucfr, lcf, less, pager, zstdless
- handling: Fixed. A placeholder repeated after the long spelling is the value once, so the description does not open with it. A short's glued `[n]` that the long repeats as `=[n]` is the long's value, and the short is `-d`. `--x=[v]` in an aligned table is drawn `=[v]` as written. A short ending in a comma, a gap and a long spelling is one alias run. A `Usage: <tool>` line over flag rows after the first usage block is another usage form. Fixtures: `corpus/ucf/audit-seed`, `corpus/lcf/3.0043+nmu1`, `corpus/less/590`.
- fleet: same sweep: ucf and lcf changed (ucf gained `-d, --debug` for `-dn, --debug` and `-p, --purge` for `-p`), ucfr gained the `--state-dir` description, and less, pager and zstdless draw `--pattern=[pattern]` and `--prompt=[prompt]` as written.

### S-265: a colon-glued bracket of plain words is a set of values

- id: S-265
- looks like: |
      -verbose:[class|module|gc|jni]
- tools: java
- handling: Fixed. The bracket is the flag's choices and draws `:[{…}]`. A bracket holding placeholders (`-ea[:<packagename>...|:<classname>]`) is unchanged. Fixture: `corpus/java/audit-seed`.
- fleet: same sweep: only java changed (`-verbose` carries four choices).
### S-266: sentence spacing in prose under the usage block

- id: S-266
- looks like: |
      Write an unambiguous representation, octal bytes by default,
      of FILE to standard output.  With more than one FILE argument,
      concatenate them in the listed order to form the input.
- tools: od, autom4te, nano, awk, dmstats, mysqld_multi
- handling: Fixed. Two spaces after a full stop, `?` or `!` (optionally closed by `)` or a quote) and before a capital letter are sentence spacing, not a column gap, so the paragraph stays the root description. Any other run of two spaces still ends the prose. Fixtures: `corpus/od/9.4`, `corpus/autom4te/2.71`, `corpus/nano/7.2`.
- fleet: see the changed tools in the sweep-diff of this change.

### S-267: table rows named with a size placeholder or a unit

- id: S-267
- looks like: |
      TYPE is made up of one or more of these specifications:
        a          named character, ignoring high-order bit
        d[SIZE]    signed decimal, SIZE bytes per integer
      BYTES is hex with 0x or 0X prefix, and may have a multiplier suffix:
        b    512
        KB   1000
        K    1024
- tools: od
- handling: Fixed. In a table whose heading names a flag's value placeholder, a row named by lowercase letters with an all-caps bracketed placeholder (`d[SIZE]`) or by one to three capitals (`KB`, `M`) is a value of that flag, as `pBRE` rows already are, when every row of the table is a value; a table with other rows (`K/N`, `DMA32`) keeps none of them. Before, only the rows named by plain lowercase words were kept, so `TYPE` listed two of seven values and `BYTES` one of five. Fixture: `corpus/od/9.4`.
- fleet: see the changed tools in the sweep-diff of this change.

### S-268: usage forms opened by a bare `or`, and parenthesised notes

- id: S-268
- looks like: |
      Usage: java [options] <mainclass> [args...]
                 (to execute a class)
         or  java [options] -jar <jarfile> [args...]
                 (to execute a jar file)
- tools: java, jinfo, jstack
- handling: Fixed. A line that opens with the word `or` and then the tool's own name starts a usage form of its own. A line wholly in parentheses is a note on the form above it: it is stored as its own entry and drawn as written, without the program word. Fixtures: `corpus/java/audit-seed`, `corpus/jinfo/17.0.20`, `corpus/jstack/17`.
- fleet: see the changed tools in the sweep-diff of this change.
### S-269: a production row ends in a pipe and lists several flags

- id: S-269
- looks like: |
      OPTIONS := { -V[ersion] | -s[tatistics] | -d[etails] | -r[esolve] |
                   -h[uman-readable] | -iec | -j[son] | -p[retty] |
                   -l[oops] { maximum-addr-flush-attempts } | -br[ief] |
- tools: ip
- handling: Fixed. Every `|`-separated alternative of a production row is its own flag. A bare lower-case word of three or more letters keeps the row's pipe (`-iec |`), which makes it the spelling and not `-i` with a glued value; without the pipe the word stays a short flag (`[-hdf]`). A brace holding one lower-case word and no pipe after a flag is that flag's value, braces dropped (`-l[oops] maximum-addr-flush-attempts`). A brace holding several words stays out of the rule. Fixture: `corpus/ip/6.1.0-options`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-11-09, against the build before the change: zero losses, no status change; only ip changed (21 to 25 flags, -h and -l[oops] lost their glued text). tc, bridge and rtmon rows have no pipe-ended flag row.

### S-270: an operand after a closed flag alternation

- id: S-270
- looks like: |
      git stash store [(-m | --message) <message>] [-q | --quiet] <commit>
      git stash show [-u | --include-untracked | --only-untracked] [<diff-options>] [<stash>]
- tools: git
- handling: Fixed. A flag that ends a bracketed alternation (`--quiet]`) takes no value from the word after it, so `<commit>` and `[<diff-options>]` are operands of the verb's page and drop off the parent, which lists only the placeholders its help explains. `git stash drop`, `pop`, `apply`, `save`, `git bundle verify` and `git remote prune` gain the operand their form names. Fixture: `corpus/git/2.43.0-stash`.
- fleet: full-`PATH` sweep of 2271 tools, 2026-11-09: no root flag, subcommand or positional count changed. The sweep reads roots only, so the verb pages are covered by `corpus/git/2.43.0-stash` and the git fixtures (bundle verify, remote prune, stash drop, pop, apply, save gained their operand).

### S-271: a verb named only in a usage form

- id: S-271
- looks like: |
      usage: git stash list [<log-options>]
         or: git stash show [-u | --include-untracked | --only-untracked] [<diff-options>] [<stash>]
         or: git stash drop [-q | --quiet] [<stash>]
- tools: git, ip, manifest
- handling: Declined. A verb that appears only in a usage form is not heading-attested (design §6, the Tier B gate), so it is never probed; its page comes from the usage form alone, with the operands and flags that form names. Probing it was measured and refused. In mandible's scratch directory `git stash show --help` answers only `fatal: not a git repository`, so the page would still be empty. Verbs such a probe would reach act on `-h`: iproute2 reads it as an operand in `ip link set -h` and `ip link delete -h`, `ip mptcp monitor -h` runs until killed, `git bisect start` and `git bisect run` act on the repository, `manifest export -h` writes a file named `-h` and `manifest import -h` runs `sudo apt`.
- fleet: not measured. The git answer was checked under containment on 2026-11-09.

### S-272: a bracketed single-dash word that only the usage form shows

- id: S-272
- looks like: |
      Usage: ip [ OPTIONS ] OBJECT { COMMAND | help }
             ip [ -force ] -batch filename
- tools: ip, tc
- handling: Fixed. A usage-only single-dash word of four or more letters, named as a whole word on two lines of the document (one line when the page abbreviates three single-dash words), is a flag when the finished flags neither spell it nor list every one of its letters as a short flag. `-force` reads as `-f` with the value `orce` first, and `-f[amily]` made it a duplicate. `rpcbind [-adhilswfr]` and `blkmapd [-hdf]` stay bundles. The flag has no description. Fixture: `corpus/ip/6.1.0-options`.
- fleet: full-`PATH` sweep of 2310 tools, 2026-11-10, against the build before the change: only ip gained a flag (25 to 26); tc already listed `-force`.

### S-273: an optional value whose bracket nests, after an equals sign

- id: S-273
- looks like: |
      -x [N[,...]]  --tabs=[N[,...]]
      -" [c[c]]     --quotes=[c[c]]
- tools: less, zstdless, pager, strace
- handling: Fixed. A bracket that nests another pair, directly after `=`, is one optional value joined by the `=` outside it, as for `--buffers=[N]`. It is drawn `--tabs=[N[,...]]`. Fixture: `corpus/less/590`.
- fleet: full-`PATH` sweep of 2310 tools, 2026-11-10, against the build before the change: less, zstdless and pager changed `--tabs` and `--quotes`; strace `--absolute-timestamps=[[format:]FORMAT[,...]]` changed from a required value to an optional one drawn as written. No flag count changed.

### S-274: a dotted run glued to a long name

- id: S-274
- looks like: |
      --http0.9     Allow HTTP 0.9 responses
      --tlsv1.2     Use TLSv1.2 or greater
- tools: curl, node, nodejs, linux32, linux64, setarch
- handling: Fixed. A `.digits` run glued to a long name is part of the name; a value starts only after `=` or a space. Fixture: `corpus/curl/8.5.0-all`.
- fleet: full-`PATH` sweep of 2310 tools, 2026-11-10, against the build before the change: curl, node, nodejs, linux32, linux64 and setarch changed; the names `--http0`, `--tlsv1`, `--tls-min-v1` and `--uname-2` with a value `.N` became the dotted names, and no flag was lost.

### S-275: a braced operand legend that is not a list of bars

- id: S-275
- looks like: |
      Usage: genl [ OPTIONS ] OBJECT [help] }
      where  OBJECT := { ctrl etc }
- tools: genl
- handling: Fixed. On a root page, a `NAME := { ... }` line that is not a `|` list of command words is the text of the operand NAME, as written. The operand must already exist. `ctrl` is not made a command and `etc` is not made anything. Fixture: `corpus/genl/audit-seed-text`.
- fleet: full-`PATH` sweep of 2310 tools, 2026-11-10, against the build before the change: only genl has such a line; no operand or flag count changed.

### S-276: a required value written after an equals sign

- id: S-276
- looks like: |
      -S, --suffix=SUFFIX          override the usual backup suffix
      -j, --skip-bytes=BYTES      skip BYTES input bytes first
- tools: cp, od, rescan-scsi-bus.sh, grep, du, ld, gcc
- handling: Fixed. A required value written after `=` records the `Equals` joiner and is drawn after `=`, as written. A value written after a space is unchanged. A head too wide for the pane keeps the `=` on the spelling's last line. Fixtures: `corpus/cp/9.4`, `corpus/od/9.4`, `corpus/rescan-scsi-bus.sh/audit-seed`.
- fleet: full-`PATH` sweep of 2310 tools, 2026-11-10, against the build before the change: 587 tools changed the join of 4953 flags from none or separate to equals, and no other field of those flags changed. Families: binutils and gcc (ar, as, ld, nm, size, strip, gprof, gcc), autotools (autoconf, autom4te, aclocal), coreutils and util-linux (cp, du, env, expand, nl, od, pr, uniq, xargs, grep), MariaDB and aria tools, llvm tools, node, sg3_utils, systemd and git. Rows that differed only by `=` against a space (`-e=<file>` and `-e <file>` of llvm-addr2line-18 and llvm-symbolizer-18) no longer fold into one, so each gained a flag.

### S-277: a full-stop sentence that heads a block

- id: S-277
- looks like: |
      Copy SOURCE to DEST, or multiple SOURCE(s) to DIRECTORY.

      Mandatory arguments to long options are mandatory for short options too.
        -a, --archive                same as -dR --preserve=all
- tools: cp, uniq, du, env, expand, nl, od, pr, bzless, ip6tables-translate, sha1sum, xargs, sg_sanitize, pngfix
- handling: Fixed. A sentence ending in a full stop that heads an indented block is no group label (S-011). It is added to the end of the node description as its own paragraph, with the unbroken lines of its paragraph above it, unless the description holds it already. A paragraph with a usage line, a line under a differently indented line (a table row) and a colon label above it are left out; a block under an ignorable heading is skipped. Colon headings stay group labels. Fixtures: `corpus/cp/9.4`, `corpus/uniq/9.4`, `corpus/od/9.4`.
- fleet: full-`PATH` sweep of 2310 tools, 2026-11-10, against the build before the change: 94 root descriptions gained the sentence (GNU coreutils with `Mandatory arguments ...`, apt, iptables family, bzip2 family, sha*sum, skill, snice, wc, ntfsclone), no flag, subcommand or positional lost.

### S-278: the most complete fuller help a tool lists

- id: S-278
- looks like: |
      -h      -- print basic options
      -h long -- print more options
      -h full -- print all options (including all format and codec specific options, very long)
      -h type=name -- print all options for the named decoder/encoder/demuxer/muxer/filter/bsf/protocol
- tools: ffmpeg, curl
- handling: Fixed. When a help lists several fuller help invocations, the one with the most complete word (`all`, then `full`) is probed once, with the flag the tool wrote (`-h full`, `--help all`). `-h long` is never probed when `-h full` is listed, and a templated form such as `-h type=name` is never built. `InertArgv::HelpExpand` carries the flag (`--help` or `-h`) and stays a closed shape. Fixture: `corpus/ffmpeg/6.1.1`.
- fleet: full-`PATH` sweep of 2310 tools, 2026-11-10: only ffmpeg changed, from 91 flags (`incomplete`) to 5808 (`ok`) in one extra probe, 9.5 s in total. The other 21 tools near the 10 s cap have identical fingerprints on both builds.

### S-279: a flag table inside the leading paragraph

- id: S-279
- looks like: |
      usage: /usr/bin/python3 [option] ... [-c cmd | -m mod | file | -] [arg] ...
      Options (and corresponding environment variables):
      -b     : issue warnings about converting bytes/bytearray to str and comparing
      -B     : don't write .pyc files on import; also PYTHONDONTWRITEBYTECODE=x
- tools: python3
- handling: Fixed. When the first paragraph holds a headingless flag table (S-165's test, now also applied when a blank line comes later), the table's column-0 rows and the colon label above it are not description. The label stays the flags' group. The tail recovery of S-165 still applies only when the table runs to the end of the document. Fixture: `corpus/python3/3.12`.
- fleet: full-`PATH` sweep of 2310 tools, 2026-11-10: 8 roots stopped repeating their table as description (python3, python3.11, python3.12, fail2ban-python, containerd-shim-runc-v2, docker-proxy, sar, sar.sysstat); the label stays as the flags' group. No flag lost.

### S-280: usage-form verbs after an options placeholder

- id: S-280
- looks like: |
      kernel-install [OPTIONS...] COMMAND ...

      Usage:
        kernel-install [OPTIONS...] add [[[KERNEL-VERSION] KERNEL-IMAGE] [INITRD ...]]
        kernel-install [OPTIONS...] remove KERNEL-VERSION
- tools: kernel-install
- handling: Fixed. A program-name line that opens the document, names `COMMAND` and sits above a bare `Usage:` label is the first usage form, not description. When a form names the `COMMAND` slot, a lower-case word in that slot of a sibling form is a command, also after an `[OPTIONS...]` placeholder (S-215, S-271). Each verb's page comes from its usage form only and is never probed. A dispatch form may carry dots (`COMMAND ...`). Fixture: `corpus/kernel-install/255`.
- fleet: full-`PATH` sweep of 2310 tools, 2026-11-10: only kernel-install changed, from 0 to 5 commands and from 3 to 7 positionals counted across the verb pages. No other tool gained or lost a command.

### S-281: a sentence line under a usage line

- id: S-281
- looks like: |
      Usage: elfedit <option(s)> elffile(s)
       Update the ELF header of ELF files
       The options are:
- tools: elfedit, readelf, pngfix, sg_emc_trespass
- handling: Fixed. A hanging-indent line under a usage line that does not start with the program name and is not a usage form is description when fewer than half its words are ALL-CAPS (`ELF` in a sentence); before, any ALL-CAPS word kept it in the usage form, where it invented a positional. Fixtures: `corpus/elfedit/2.42`, `corpus/readelf/2.42`, `corpus/pngfix/1.6.43`.
- fleet: full-`PATH` sweep of 2310 tools, 2026-11-10: elfedit and readelf lose the invented `ELF` operand and gain their description; pngfix, sg_emc_trespass and sg_sanitize gain theirs. No flag lost.

### S-282: a head whose spelling ends in a comma and goes on at the next line

- id: S-282
- looks like: |
      -e inject=SET[:error=ERRNO|:retval=VALUE][:signal=SIG][:syscall=SYSCALL]
                [:delay_enter=DELAY][:when=WHEN],
      --inject=SET[:error=ERRNO|:retval=VALUE][:signal=SIG][:syscall=SYSCALL]
                [:delay_enter=DELAY][:when=WHEN],
                       perform syscall tampering for the syscalls in SET
- tools: strace
- handling: Fixed. A dash-led line with no column gap, plus the deeper lines under it that open with `[`, is one head. When that head ends in a comma and a dash-led line without a column gap follows, the next head is read as the next spelling of the same option. The bracket lines are glued to the value with no space, and the comma that ends the last head is dropped. The option is one row with both spellings, the whole value and the text below. Fixture: `corpus/strace/6.8`.
- fleet: full-`PATH` sweep of 2311 tools, 2026-12-19, against the build before the change: only strace moved, from 70 to 68 flag rows (`-e inject` and `-e trace` each one row, with the whole value and the text). No flag lost.

### S-283: a doubled letter and a long spelling after a comma

- id: S-283
- looks like: |
      -tt, --absolute-timestamps=[time,]us
      -DD, --daemonize=pgroup
      -ff, --follow-forks --output-separately
- tools: strace, mvn
- handling: Fixed. One letter written two or three times, then a comma and a `--long`, is a spelling of its own (`-tt`), never the single letter with an invented value. The long option keeps its value, and the row may name two longs side by side after it. The value is not read as glued to the comma. Related: S-034, S-035. Fixture: `corpus/strace/6.8`.
- fleet: full-`PATH` sweep of 2311 tools, 2026-12-19, against the build before the change: strace gained `-DD`, `-DDD`, `-ff` with `--output-separately`, `-qq`, `-qqq`, `-tt`, `-ttt`, `-xx` and `-yy`, each with the long option's value; mvn `-ff, --fail-fast` lost an invented `-f` spelling and value. No flag lost.

### S-284: a command row names the command and its aliases

- id: S-284
- looks like: |
      COMMANDS:
         new, n          Generate a new migration file
         rollback, down  Rollback the most recent migration
         help, h         Shows a list of commands or help for one command
- tools: dbmate, cargo, ctr, containerd, runc
- handling: Fixed. In a command list, a name column of comma-joined command-shaped names is one command: the first name is the command and the others are its aliases. A row may have three or more names, and operand placeholders may follow the last one. The row needs a description: a wrapped word list (`view, whoami`) is not a command. A column with any non-name part is still dropped. pnpm prints the short alias first (`ln, link`) and is read by the ragged-row rule (S-104). Fixture: `corpus/dbmate/2.38.2`.
- fleet: full-`PATH` sweep of 2311 tools, 2026-12-20: 4 tools gained commands (cargo +5, ctr +9, containerd +1, runc +1, each with its aliases), each read on the rendered page. No flag, command or status loss; the 19 tools near the 10 s cap are identical on both builds.

### S-285: a left-edge paragraph after the options is not the last option's values

- id: S-285
- looks like: |
          --image-policy=POLICY     Specify disk image dissection policy

      This program may also be invoked as 'installkernel':
        installkernel  [OPTIONS...] VERSION VMLINUZ [MAP] [INSTALLATION-DIR]
- tools: kernel-install, certbot, letsencrypt, h2xs, mbim-network, qmi-network, pango-segmentation, pngfix, rustup, sqfscat, unsquashfs, start-stop-daemon
- handling: Fixed. A heading at the left margin after a blank line, with a block that no flag owns, joins the node description as written (heading, then the rows indented). Before, its rows became the values of the last flag. When the block ends on a sentence without its full stop and a `$1 label:` list follows a blank line, the list joins it. Fixtures: `corpus/kernel-install/255`, `corpus/pngfix/1.6.43`.
- fleet: full-`PATH` sweep of 2311 tools, 2026-12-20: 12 tools stopped hanging the paragraph's rows on the last flag as values (kernel-install, certbot, letsencrypt, h2xs, mbim-network, qmi-network, pango-segmentation, pngfix, rustup, sqfscat, unsquashfs, start-stop-daemon), each read on the rendered page. No flag lost.

### S-286: a value list ends in a word with a free tail

- id: S-286
- looks like: |
      --entry-token=machine-id|os-id|os-image-id|auto|literal:…
- tools: kernel-install
- handling: Fixed. In a `|` list of lowercase words, the last choice may be a word followed by `:…` or `:...`. It is a value, kept as printed. Fixture: `corpus/kernel-install/255`.
- fleet: full-`PATH` sweep of 2311 tools, 2026-12-20: only kernel-install changed (`--entry-token` from no values to five). No other tool changed.

### S-287: a plural label and a comma list under an option are its values

- id: S-287
- looks like: |
      -e EXPR        a qualifying expression: OPTION=[!]all or OPTION=[!]VAL1[,VAL2]...
         options:    trace, abbrev, verbose, raw, signal, read, write, fault,
                     inject, status, quiet, kvm, decode-fds
- tools: strace
- handling: Fixed. Inside an option's text, a lowercase plural word and a colon that start their own line, followed only by a comma list of three or more values, give the option its values. The list may wrap, and a name with a text in parentheses (`dev (device major/minor)`) is a value with that text. A word list that forgets the comma, every word opening with `%`, is split there. The label and the list leave the description. A singular label, a list with prose (`format: none, time, or unix; default is time`), and a list that runs into a sentence stay text. Fixture: `corpus/strace/6.8`.
- fleet: full-`PATH` sweep of 2311 tools, 2026-12-20, against the build before the change: only strace changed (`-e`, `--trace`, `--status`, `--quiet`, `--decode-fds` and `-X` gained values, with the label and list gone from their text). No flag lost. ripgrep's `--hyperlink-format` `aliases:` list runs into a sentence, so it stays text.

### S-288: rows of a number, a word and a text under an option are its values

- id: S-288
- looks like: |
      -I INTERRUPTIBLE, --interruptible=INTERRUPTIBLE
         1, anywhere:   no signals are blocked
         2, waiting:    fatal signals are blocked while decoding syscall (default)
- tools: strace
- handling: Fixed. Two or more rows straight under an option head, deeper than it, each a number, a comma, a word, a colon and a text, are the option's values. The value is kept as printed without the colon (`1, anywhere`), and the lines that wrap under a row belong to its text. Fixture: `corpus/strace/6.8`.
- fleet: full-`PATH` sweep of 2311 tools, 2026-12-20: only strace's `-I` changed, from one run-on description to four values with their text. No flag lost.

### S-289: the lines under a `NAME :=` line are its text

- id: S-289
- looks like: |
      IFADDR := PREFIX | ADDR peer PREFIX
                [ broadcast ADDR ] [ anycast ADDR ]
                [ label IFNAME ] [ scope SCOPE-ID ] [ metric METRIC ]
- tools: ip
- handling: Fixed. A legend's text continues over every line indented deeper than the `NAME :=` line, until a blank line, a line holding `:=` or a line that is not deeper. Wrapped text under an open bracket still continues as before. Words in the longer text name no operand unless a legend defines them. Fixture: `corpus/ip/6.1.0-address`.
- fleet: full-`PATH` sweep of 2311 tools, 2026-12-20: no root page changed. Of the 66 iproute2 command pages read before and after, 9 changed, all fuller (`ip address`, `ila`, `monitor`, `mrule`, `nexthop`, `ntable`, `ntbl`, `route`, `rule`); `ip route` shows 8 more defined operands and `ip rule` and `ip mrule` one more (`SUPPRESSOR`), each with its definition.

### S-290: a short option names a setting by keyword, and its long spelling repeats it

- id: S-290
- looks like: |
      -e decode-fds=SET, --decode-fds=SET
                     what kinds of file descriptor information details to decode
- tools: strace
- handling: Fixed. When a short option's value is `NAME=X` and the long spelling on the same row is `--NAME=X` with the same `X`, the row has one value `X`, joined to the long spelling by `=`. The short spelling carries the keyword `NAME` (`Spelling::keyword`), so it is `-e decode-fds` and never a bare `-e`. The page draws `--decode-fds=SET` with `or -e decode-fds=SET` beneath it. Search finds the row by `-e` or by the keyword. `-p PID, --attach=PID` and `-E VAR=VAL, --env=VAR=VAL` are not this shape. Fixture: `corpus/strace/6.8`.
- fleet: full-`PATH` sweep of 2311 tools, 2026-12-20: only strace changed, 14 rows (`-e` with `trace`, `signal`, `status`, `trace-fds`, `abbrev`, `verbose`, `raw`, `read`, `write`, `quiet`, `kvm`, `decode-fds`, `inject`, `fault`). No flag lost; each row now carries its keyword on the short spelling.

### S-291: a bracketed prefix glued to the rest of a value

- id: S-291
- looks like: |
      -R, --repo [HOST/]OWNER/REPO
      -x, --proxy [protocol://]host[:port]
      --fixup [(amend|reword):]commit
- tools: gh, curl, git, ssh, slogin
- handling: Fixed. A bracket group ending in `/`, `@`, `:` or `=`, with a letter or digit right after it, is the start of one required value, kept as written up to the next space, `,` or `|` outside brackets. Fixtures: `corpus/gh-pr-list/2.45.0`, `corpus/curl/8.5.0-all`, `corpus/git/2.43.0-operands`.
- fleet: full-`PATH` sweep of 2311 tools, root pages: curl (`--proxy`, `--preproxy`), ssh and slogin (`-D [bind_address:]port`) changed. gh subcommand pages with `--repo` changed too.

### S-292: a short spelling with a comma, a wide gap, then the long spelling

- id: S-292
- looks like: |
      -m,                              --memdisk=FILE         embed FILE as a memdisk image
- tools: grub-mkimage
- handling: Fixed. The comma joins the two cells into one alias run, however wide the gap between them. Fixture: `corpus/grub-mkimage/2.12`.
- fleet: same sweep: only grub-mkimage changed.

### S-293: a flush-left line inside a row's description

- id: S-293
- looks like: |
      -m,  --memdisk=FILE         embed FILE as a memdisk image
    Implies `-p (memdisk)/boot/grub' and overrides
                                 any prefix supplied previously
- tools: grub-mkimage
- handling: Fixed. In an indented option table, a line at the left margin with no blank line before it is part of the row above when the next line resumes at a description column the table already uses. A line ending in `:`, opening with a dash or holding a column gap ends the table as before. Fixture: `corpus/grub-mkimage/2.12`.
- fleet: same sweep: only grub-mkimage changed.

### S-294: option rows inside a command section

- id: S-294
- looks like: |
      obtain, install, and renew certificates:
          (default) run   Obtain & install a certificate in your current webserver
          certonly        Obtain or renew a certificate, but do not install it
         -d DOMAINS       Comma-separated list of domains to obtain a certificate for

      manage certificates:
          certificates    Display information about certificates you have from Certbot
- tools: certbot, letsencrypt
- handling: Fixed. When option rows appear inside a command section headed `…:`, a later `…:` heading at the same indent whose rows are all described command names is a command section too. A `(default)` mark before a command name opens that command's text. Fixture: `corpus/certbot/2.9.0`.

### S-295: a long value list with capitalised names

- id: S-295
- looks like: |
      --input-osabi [none|HPUX|NetBSD|GNU|Linux|Solaris|AIX|Irix|FreeBSD|TRU64]
                                  Set input OSABI
- tools: elfedit
- handling: Fixed. A `|` list of five or more words, one of them lowercase, is the option's values, each as printed. A shorter list with a capitalised word (`all|unmanaged|Number`, `DIR|FILE`) stays a placeholder. Fixture: `corpus/elfedit/2.42`.

### S-296: a doubled short flag written after a short flag

- id: S-296
- looks like: |
      -D -RR        Do whatever is needed to get a screen session.
- tools: screen
- handling: Fixed. One short flag followed by one doubled letter keeps the second word as written, so the row reads `-D -RR`, the way `-d -r` does. Fixture: `corpus/screen/4.09.01`.

### S-297: lowercase operands after the flag groups

- id: S-297
- looks like: |
      usage: scp [-346ABCOpqRrsTv] [-c cipher] [-D sftp_server_path] ... source ... target
- tools: ssh, slogin, scp, sftp, e2fsck, mke2fs, tune2fs, badblocks, host, xfs_metadump, makedeltarpm, tic, crontab, zipcloak
- handling: Fixed. When a labelled synopsis holds no other operand, every word ahead of the tail is a `[-...]` group and one group names its value in lowercase, the trailing lowercase words are positionals. A word or bracket of another kind in the tail, or a first word such as `command`, leaves the line unread. Fixtures: `corpus/ssh/9.6p1`, `corpus/scp/9.6p1`.
- fleet: 32 tools gain positionals on a full-PATH sweep, zero flags, subcommands or positionals lost, 2026-12-23

### S-298: a hard-wrapped paragraph under an indented heading block

- id: S-298
- looks like: |
      DESCRIPTION
        checks each PNG file on the command line for errors.  By default errors are
        not output and the program just returns an exit code and prints a summary.

        Setting one of the "OUTPUT" options causes the possibly modified file to
        be written to a new file.
- tools: pngfix
- handling: Fixed. Lines at one indent are one paragraph: indented past the text's margin, a line joins the one above when that one is long enough to have been wrapped. A row (bullet, number or `$N` label, column gap), a line opening with a dash or other symbol, an example invocation and a block indented under a row or a `:` line keep their breaks. Blank lines between paragraphs are kept, and so is a paragraph's indent. Fixture: `corpus/pngfix/1.6.43`.
