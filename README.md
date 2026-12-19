<div align="center">
     
<img width="256" height="256" alt="logo" src="https://github.com/user-attachments/assets/c1f6d254-1488-4d4d-ac94-b3ad273d7bb7" />


# mandible

*A TUI manual for every command-line tool you have*

[![CI](https://github.com/AS-FOSS/mandible/actions/workflows/ci.yml/badge.svg)](https://github.com/AS-FOSS/mandible/actions/workflows/ci.yml)
[![framework support](https://github.com/AS-FOSS/mandible/actions/workflows/frameworks.yml/badge.svg)](https://github.com/AS-FOSS/mandible/actions/workflows/frameworks.yml)
[![crates.io](https://img.shields.io/crates/v/mandible.svg?style=flat-square)](https://crates.io/crates/mandible)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg?style=flat-square)](#license)
![Platform](https://img.shields.io/badge/platform-linux%20%7C%20macOS-lightgrey.svg?style=flat-square)

[How it works](#how-it-works) • [Accuracy](#is-it-actually-universal) • [Install](#install) • [Wiki](https://github.com/AS-FOSS/mandible/wiki) • [Contributing](#contributing)

</div>

`man` tells you about one command. `--help` tells you about one invocation. Neither explores a tool you don't already know.

```console
$ mandible docker
```

<p align="center">
     
<img width="1360" height="828" alt="mandible-0 9 0-demo" src="https://github.com/user-attachments/assets/bf9e3d32-f8f2-4e33-a82b-a537cea87f55" />

  <br>
  <em>A tree of every command, subcommand and flag on the left. The selected one's documentation on the right.</em>
</p>





> [!TIP]
> Try running `mandible mandible`

## How it works

mandible asks the tool itself. It reads the tool's `--help`, its shell completion
script when one is installed, and its own completion protocol where it has one
(cobra's `__complete`, for example).

There is no per-tool code: no list of known tools, no hand-written definitions that
fall out of date. Most help text is printed by one of a small set of argument-parsing
libraries, so mandible works out which one produced it and reads it with that
library's grammar:

<div align="center">
     <table>
       <tr><td><b>Rust</b></td><td>clap (v2, v3/v4)</td></tr>
       <tr><td><b>Go</b></td><td>cobra, urfave/cli, stdlib flag</td></tr>
       <tr><td><b>Python</b></td><td>argparse, click, docopt</td></tr>
       <tr><td><b>JavaScript</b></td><td>commander, yargs, oclif</td></tr>
       <tr><td><b>Java / .NET</b></td><td>picocli, System.CommandLine</td></tr>
       <tr><td><b>Others</b></td><td>GNU argp/getopt_long, busybox, Symfony Console, OptionParser/Thor, BSD-terse</td></tr>
     </table>
</div>

Help written by hand is read with general rules for the common layouts. When mandible
cannot make sense of a page, `t` still shows it as the tool printed it.

> [!TIP]
> Open straight at a subcommand: `mandible cargo clippy`. Subcommands that live
> as separate `<tool>-<sub>` binaries (`cargo-clippy`, `git-lfs`) show up too,
> marked `unverified`: they were found on `PATH`, not in the parent's own help.

## Is it actually universal?

It opens any tool, but it does not read every tool correctly yet.

<p align="center">
  <img alt="Share of tools read fully correctly per release, from 19% in 0.1.7 to 61% in 0.9.0, with a goal line at 90%" src="docs/charts/accuracy-light.svg" width="720">
</p>

Accuracy is checked by hand: a person compares a random sample of tools mandible was
never tuned for against each tool's own `--help`. In the latest audit, on 0.9.0, **27 of 44 tools were fully
correct (61%)**; the true rate is likely between 47% and 74%. A tool only counts as correct
when every one of its flags and subcommands is read right. Every older release is scored
on the same tools, which gives the line above, and the dashed line is the goal: 90%.
In other words: pick a tool mandible has never been tested against, and about 6 times
in 10 every flag and subcommand comes out right. [How the numbers are made](docs/accuracy.md).

## Install

Linux and macOS, on x86_64 and arm64. The [install page](https://github.com/AS-FOSS/mandible/wiki/Install) has the commands for
[Homebrew](https://github.com/AS-FOSS/mandible/wiki/Install#homebrew), [Debian and Ubuntu](https://github.com/AS-FOSS/mandible/wiki/Install#debian-and-ubuntu),
[Fedora and EPEL](https://github.com/AS-FOSS/mandible/wiki/Install#fedora-and-epel), [Nix](https://github.com/AS-FOSS/mandible/wiki/Install#nix),
[Cargo](https://github.com/AS-FOSS/mandible/wiki/Install#cargo) and [direct downloads](https://github.com/AS-FOSS/mandible/wiki/Install#direct-download).

## Learn more

Press `?` inside mandible for the keys and settings. The [wiki](https://github.com/AS-FOSS/mandible/wiki) has the rest:

| | |
|---|---|
| [Using mandible](https://github.com/AS-FOSS/mandible/wiki/Using-mandible) | Keys, searching, the raw view |
| [Configuration](https://github.com/AS-FOSS/mandible/wiki/Configuration) | Settings, themes, environment variables |
| [Shell Integration](https://github.com/AS-FOSS/mandible/wiki/Shell-Integration) | Completions, and commands onto your prompt |
| [Troubleshooting](https://github.com/AS-FOSS/mandible/wiki/Troubleshooting) | Wrong or slow tools, odd characters, running as root |

## Contributing

A tool looks wrong? Run `mandible --report <tool>` and paste the output into
[an issue](../../issues/new?template=parsing-issue.yml). It takes two minutes and is a complete contribution.

You can also [audit the tools on your own machine](https://github.com/AS-FOSS/mandible/wiki/Auditing), or
[change the code](https://github.com/AS-FOSS/mandible/wiki/Development-Setup). [Contributing](https://github.com/AS-FOSS/mandible/wiki/Contributing) explains each way in plain steps.

## License

MIT or Apache-2.0, at your option: [LICENSE-MIT](./LICENSE-MIT),
[LICENSE-APACHE](./LICENSE-APACHE).
