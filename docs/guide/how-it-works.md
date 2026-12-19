# How It Works

mandible asks the tool itself. It reads three sources and merges them:

1. The tool's `--help` text.
2. Its shell completion script, when one is installed.
3. Its own completion protocol, when it has one. Tools built with cobra answer `__complete`.

## No List of Tools

mandible has no code for any particular tool, and no database of tools that could go out of date. Most help text is
printed by a small set of libraries. mandible works out which library printed it and reads it with that library's rules.
One improvement then covers every tool built the same way.

Help written by hand is read with general rules for the common layouts. When mandible cannot make sense of a page, it
shows the text as the tool printed it and invents nothing.

## What It Runs on Your Machine

mandible has to run a tool to ask for its help. These limits apply to every run:

- Only a fixed set of help requests is ever sent, such as `--help` and `-h`. A tool is never started bare.
- The tool gets no keyboard input, and cannot reach your terminal.
- Its home, temporary and working folders are an empty one, deleted afterwards.
- It is stopped at the time limit, along with everything it started.
- mandible refuses to run as root.

A tool that ignores its arguments and writes to a fixed place on the disk is outside these limits. The full policy is
section 6 of the [design document](../design.md).

## How Accurate It Is

A person compares a random sample of tools with each tool's own help. The README shows the result for each release, and
[How accuracy is measured](../accuracy.md) explains the method. Counts of flags found are never used as accuracy,
because invented flags would raise them.
