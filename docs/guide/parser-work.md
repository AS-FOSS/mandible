# Parser Work

Parser work turns a help page that mandible reads wrongly into one it reads correctly. It has two steps, and the first
one needs no Rust. You can stop after it.

## Write the Test

A test is a saved copy of the help text and a small file saying what is wrong. It lives in
`corpus/<tool>/<version>/`.

1. Save the text the way mandible asks for it:

   ```console
   mkdir -p corpus/mytool/1.2.3 && cd corpus/mytool/1.2.3
   TERM=dumb NO_COLOR=1 COLUMNS=100 LC_ALL=C.UTF-8 mytool --help > help.txt
   ```

2. Read `help.txt`, and remove nothing. If it shows your username or private folders, pick another tool.
3. Write `meta.toml` beside it:

   ```toml
   [tool]
   name = "mytool"
   version = "1.2.3"
   platform = "fedora-44"
   captured_with = "mandible 0.9.1"

   [[capture]]
   argv = ["mytool", "--help"]
   stdout = "help.txt"

   [contract]
   expected_framework = "generic"
   min_status = "ok"
   must_contain_flags = ["--color"]

   [bless]
   provenance = "agent"

   [xfail]
   broken = true
   reason = "--color is documented but missing from the tree"
   ```

   `expected_framework` is the name `mandible --doctor mytool` prints, or `generic` when it found none.
   `must_contain_flags` is the part that fails today. Leave `provenance` as it is: it changes only when a person has
   checked the finished tree.

4. Run `cargo xtask corpus`. Your test should be listed as a known failure.
5. Open a pull request with only that folder.

[corpus/README.md](../../corpus/README.md) lists everything a test can state.

## Fix It

1. Find out what the layout is. Open the tool with `cargo run -p mandible -- mytool` and compare with `t`.
2. Look for other tools that print the same layout. [The shape atlas](../shapes.md) lists the known ones, with an id for
   each and the tools that use it.
3. Find the code. Rows, headings and usage lines are read in `mandible-extract/src/help_text/sections/`. Code comments
   name the atlas id they handle, so searching for the id finds the rule.
4. Change the general rule. The tool's name must not appear in the code.
5. Run `cargo xtask corpus`. Any other tool that changed is named, and each one has to be right.
6. Remove `[xfail]`, run `cargo xtask corpus --bless`, and compare the new `expected.snap` with `help.txt`. Blessing
   records whatever mandible read, so this comparison is the real check.

## Add a Library

A library that prints help, such as argparse or clap, is called a framework here. Adding one takes two edits:

- how to recognise it, in `mandible-extract/src/framework/`
- what its headings mean, in `mandible-extract/src/help_text/profile.rs`

Add a test from a real tool that uses it.

## When Not to Fix

Some help text is ambiguous even to a person. Showing the tool's own text is better than a guess, so a rule that would
invent flags for other tools is turned down.
