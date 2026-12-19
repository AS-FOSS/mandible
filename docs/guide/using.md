# Using mandible

```console
mandible git
```

The left side lists the tool's commands. The right side is the page of the selected one: its usage, options and
arguments. Open straight at a subcommand by naming it: `mandible git remote add`.

## Keys

`?` lists every key. These are the ones you will use most:

| Key | Does |
|---|---|
| `↑` `↓` or `k` `j` | Move |
| `→` `Enter` or `l` | Expand |
| `←` or `h` | Collapse, or go to the parent |
| `Tab` | Switch between the list and the page |
| `/` | Search names; press again to search descriptions too |
| `n` `p` | Next or previous match on the page |
| `s` | Sort the focused pane |
| `w` | Wrap long lines, or scroll them sideways |
| `t` | Show the tool's own `--help` |
| `y` | Copy the selected flag or command |
| `r` | Reload |
| `q` | Quit |

## Searching

`/` searches names: commands, and any spelling of a flag, argument or environment variable. Press `/` again to search
descriptions too.

A row matches when it contains every word you type, in any order and any case. A dash counts like any other character.
`no verify` finds `--no-verify`, and `size` finds `--blocksize`.

While you type, a dim suggestion shows where `Enter` will land. `Tab` takes the suggestion.

## The Raw View

`t` shows the tool's help exactly as the tool printed it, and `t` again goes back. Use it whenever something looks
odd. mandible reads most help correctly and some of it wrongly, and the raw view is always the tool's own text.

## Commands Marked `unverified`

Some tools find their subcommands as separate programs: `cargo clippy` runs `cargo-clippy`, and `git lfs` runs
`git-lfs`. mandible lists the ones on your `PATH`. The mark says the tool's own help does not mention them.
