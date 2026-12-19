# Troubleshooting

## A Tool Looks Wrong

Press `t` first to see the tool's own text. If mandible shows less than that text, or something different, report it:

```console
mandible --report <tool>
```

Paste the output into [an issue](https://github.com/AS-FOSS/mandible/issues/new?template=parsing-issue.yml). It holds
your tool's version and exact help text, which nobody can get back after you upgrade. Read it before you post: some
tools print your username or folders in their help.

## See What mandible Understood

```console
mandible --doctor <tool>
```

It prints the library the tool was built with, the sources mandible used, and how many commands and flags it found.

## Correct a Tool for Yourself

A file named after the tool, `~/.config/mandible/overrides/<tool>.toml`, wins over what mandible read:

```toml
[[flags]]
long = "output"
short = "o"
description = "Write the result to this file"

[[node]]
path = ["build"]
summary = "Compile the project"
```

`[[flags]]` corrects the tool's own flags, and `[[node]]` one of its subcommands. Please report the tool as well, so the
fix reaches everyone.

## A Tool Takes Too Long

mandible stops waiting for a tool's help after 30 seconds. `r` tries again with a longer limit of two minutes.
`--doctor` and `--report` wait as long as needed with `--no-timeout`.

## Broken Characters or Colours

Set `MANDIBLE_ASCII=1` if borders and arrows look wrong. Set `NO_COLOR=1`, or pick another
[theme](configuration.md#themes), if the colours are hard to read.

## Running as Root

mandible refuses to start as root. Some tools contact a system service even when asked for help, and as root that can
change something. `--allow-root` starts it anyway.
