# Contributing

You do not need to know Rust, or how the parser works, to help. Pick the row that fits the time you have:

| You want to | Time | You need |
|---|---|---|
| [Report a tool that looks wrong](#report-a-tool) | 2 minutes | mandible |
| [Audit your own tools](auditing.md) | 10 to 30 minutes | Rust and Git |
| [Turn a wrong tool into a test](parser-work.md#write-the-test) | 30 minutes | Git and a text editor |
| [Change the code](development.md) | an evening | Rust |

## Report a Tool

```console
mandible --report <tool>
```

Paste the output into [a new issue](https://github.com/AS-FOSS/mandible/issues/new?template=parsing-issue.yml) and say
what you expected. A screenshot helps when the problem is how something looks. That is the whole contribution: the
report holds the tool's version and exact text, and anyone can continue from there.

If many tools built with the same library look wrong, use the
[framework form](https://github.com/AS-FOSS/mandible/issues/new?template=framework-request.yml).

## What Happens to a Report

1. The tool's help text is saved in the repository as a test that is expected to fail.
2. The cause is found. It is nearly always a layout that other tools share.
3. The general rule is fixed, and the change is compared across a machine's whole set of tools.
4. The test now has to pass in every later version.

Reporters are thanked by name in the notes of the release that has the fix.

## The One Rule

mandible never contains code for one particular tool. A fix teaches it a layout or a library, so every similar tool
improves. A change that checks for a tool's name will be asked to become a general one.

## Who Writes the Code

AI agents write most of mandible's code. The maintainer decides what is built, checks parser changes on screen and
judges the project's own accuracy audits by eye. The project leans on checks because of that: hundreds of saved help
pages are read again on every change. Your change can be written by hand or with help. It has to pass the same checks,
and you should be able to explain it.

## Suggest Something Else

Open [an issue](https://github.com/AS-FOSS/mandible/issues/new/choose). For a larger change, ask there before you build
it.
