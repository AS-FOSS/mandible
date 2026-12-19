# Auditing

An audit is you looking at a tool in mandible and saying whether it is right. The project's own figures come from one
Ubuntu machine on ARM. The tools on yours are probably ones mandible has never been checked against.

## Run One

You need Git and [Rust](https://rustup.rs) 1.88 or newer. The first run builds mandible.

```console
git clone https://github.com/AS-FOSS/mandible && cd mandible
cargo xtask audit contribute
```

1. It asks for your GitHub login, which names the folder your results go in.
2. It picks twenty random tools from your `PATH`. Add `--sample 5` for a shorter audit.
3. It asks each picked tool for its help, within the
   [limits every run has](how-it-works.md#what-it-runs-on-your-machine).
4. It tells you how to open them, one after another, in mandible.
5. When every tool has a verdict, it prints the Git commands that open your pull request. You run them yourself. `-S` in the
   commit command signs the commit; leave it out if you do not sign yours.

Every verdict is saved at once. Stop whenever you like and run the same command to continue.

## Judge a Tool

Press `t` to see the tool's own text, compare, and press one of these:

| Key | Verdict | Meaning |
|---|---|---|
| `c` | Correct | Every flag and subcommand is there and right |
| `i` | Incomplete | Something is missing |
| `w` | Wrong | Something is shown that is not true |
| `s` | Skip | You cannot tell, or the tool has no help |

Incomplete and wrong ask for a short note, such as "`--color` is missing".

Judge the flags and the subcommands. Rough descriptions and layout do not count against a tool.

Judge by eye, in mandible. Please use no AI and no scripts for the verdicts: finding what a program missed is the whole
point.

## What Happens Next

Your pull request adds two files under `audit/submissions/<your login>/`. After it is merged, wrong and incomplete tools
become tests or issues that name your audit. You are credited in the release notes.
