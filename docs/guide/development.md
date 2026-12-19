# Development Setup

## Build and Run

You need Git, [Rust](https://rustup.rs) 1.88 or newer, and a C compiler for linking.

```console
git clone https://github.com/AS-FOSS/mandible && cd mandible
cargo run -p mandible -- git
```

That is the whole setup. The last line builds mandible and opens `git` in it.

## Check Your Change

```console
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo xtask corpus
```

The last command reads every saved help page again and names each tool whose result changed. Pull requests run all of
this too, so you can open one and let it check for you. `scripts/preflight.sh` runs these and the repository's own
checks in one go, and needs `cargo install cargo-nextest`.

## Where Things Are

| Folder | What it does |
|---|---|
| `mandible/` | The command itself: options, `--doctor`, `--report` |
| `mandible-tui/` | Everything on screen |
| `mandible-extract/` | Runs tools and reads their help. The parser is in `src/help_text/` |
| `mandible-core/` | The tree that everything else reads or draws |
| `mandible-search/` | Search |
| `corpus/` | Saved help pages, with what mandible must read from each |
| `xtask/` | Project commands, started with `cargo xtask` |

A change to how something looks belongs in `mandible-tui/`. A tool that is read wrongly belongs in `mandible-extract/`:
see [Parser Work](parser-work.md).

## Rules the Checks Hold

- Only `mandible-extract/src/exec/` may start a program. A test fails otherwise.
- Text from a tool is cleaned through `mandible_core::Text` before anything uses it.
- No `unsafe` code, apart from two reviewed places.

## Open a Pull Request

Say what changes and why, and how you checked it. A screenshot helps for anything visible. One change per pull request
is easiest to review.

[CONTRIBUTING.md](../../CONTRIBUTING.md) has the remaining rules for code, and the [design document](../design.md)
explains the reasons behind them. You do not have to read the design document first.
