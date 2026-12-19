//! `mandible`: the binary. Wires the extraction pipeline, the cache, and the
//! TUI together; also hosts the non-interactive `--doctor` diagnostic.

#![forbid(unsafe_code)]
// Size ceilings. Both lints are opt-in; the thresholds live in the
// workspace `clippy.toml`, and CI's `-D warnings` makes them gates.
#![warn(clippy::too_many_lines)]
#![warn(clippy::cognitive_complexity)]

mod app_runner;
mod background;
mod cli;
mod discovery;
mod doctor;
#[cfg(test)]
mod doubles;
mod intro;
mod pipeline;
mod probing;
mod queue;
mod raw_view;
mod reload;
mod report;
mod root_guard;
mod shell_init;

use clap::{CommandFactory, Parser};
use cli::Cli;
use mandible_tui::terminal::Sink;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_env("MANDIBLE_LOG"))
        .with_writer(std::io::stderr)
        .try_init()
        .ok();

    let cli = Cli::parse();

    if let Some(shell) = cli.completions {
        let mut cmd = Cli::command();
        let bin_name = cmd.get_name().to_string();
        clap_complete::generate(shell, &mut cmd, bin_name, &mut std::io::stdout());
        return Ok(());
    }

    if let Some(shell) = cli.shell_init {
        print!("{}", shell.snippet());
        return Ok(());
    }

    // Before any probe spawns (spec §6 rule 10): the TUI, `--doctor`,
    // `--report` and `--review` all pass through here first, and nothing
    // above this point resolves or runs a tool.
    if let Some(refusal) = root_guard::refusal(nix::unistd::Uid::effective(), cli.allow_root) {
        anyhow::bail!(refusal);
    }

    if let Some(seed) = cli.review {
        if !Sink::Stdout.is_tty() {
            anyhow::bail!(
                "mandible --review requires an interactive terminal (stdout is not a tty)."
            );
        }
        return app_runner::run_review(&cli.audit_dir, seed);
    }

    let Some(tool) = cli.target_tool() else {
        // The same shape and exit status as clap's own usage errors. On
        // stderr, so nothing reading stdout is handed text it did not ask for.
        Cli::command()
            .error(
                clap::error::ErrorKind::MissingRequiredArgument,
                "no tool given",
            )
            .exit();
    };
    let tool = tool.to_string();

    if let Some(refusal) = cli.subcommand_path_conflict() {
        anyhow::bail!(refusal);
    }

    // `mandible mandible` plays the intro, then opens mandible's own page.
    let own_page = tool == env!("CARGO_PKG_NAME");
    if own_page {
        put_this_binary_first_on_path();
    }
    let play_intro = own_page && cli.requested_path().is_none() && !cli.print_selection;

    let resolved = mandible_extract::resolve_tool(&tool);
    // Process-signalling and machine-state tools are no longer refused
    // outright: `--help` is measured harmless on all of them and is where
    // their flag list lives, so they open like any other tool and the exec
    // chokepoint restricts them to that one shape (spec §6 rule 0). The
    // visible consequence is that they never gain a subcommand tree, which
    // is correct — they do not have one.

    // The standard cap applies unless `--no-timeout` lifts it for the
    // diagnostics, which run on this thread.
    let diagnostic_limit = cli.diagnostic_limit();

    if let Some(report_tool) = &cli.report {
        mandible_extract::exec::with_extract_limit(diagnostic_limit, || {
            let loaded = pipeline::load(report_tool);
            report::print_report(&loaded);
        });
        // Unlike `--doctor` below, this never bails on an empty root: the
        // whole point of `--report` is to hand a maintainer *something*
        // paste-ready even when extraction found nothing at all — the
        // printed block already says so (`doctor::build_report`'s own
        // "no tier produced a root node" line), and a non-zero exit here
        // would just make that block harder to pipe/redirect for no
        // benefit.
        return Ok(());
    }

    if let Some(doctor_tool) = &cli.doctor {
        let loaded = pipeline::load_within(doctor_tool, diagnostic_limit);
        let ok = loaded.root.is_some();
        doctor::print_report(&loaded);
        // Note: deliberately `anyhow::bail!` rather than
        // `std::process::exit`, so `std::process` stays confined to
        // `mandible-extract/src/exec/` workspace-wide (spec §6, §8) — even
        // though `exit` doesn't spawn anything, keeping the grep-based
        // invariant test literal and unambiguous is worth the minor
        // indirection.
        if !ok {
            anyhow::bail!("doctor: no extraction tier produced a result for {doctor_tool:?}");
        }
        return Ok(());
    }

    // Which stream the UI is drawn on, decided once here and carried
    // everywhere that touches the terminal (`mandible_tui::terminal::Sink`).
    // Under `--print-selection` stdout is the calling shell's, so the UI
    // moves to stderr and stdout carries the composed command and nothing
    // else.
    let sink = if cli.print_selection {
        Sink::Stderr
    } else {
        Sink::Stdout
    };

    if !sink.is_tty() {
        let stream = sink.name();
        if cli.print_selection {
            anyhow::bail!(
                "mandible --print-selection draws on stderr, and {stream} is not a tty. \
                 Run it with stderr attached to your terminal — \
                 `sel=$(mandible --print-selection {tool})` does that, and \
                 `mandible --shell-init bash` prints a binding that does it for you."
            );
        }
        anyhow::bail!(
            "mandible requires an interactive terminal ({stream} is not a tty). \
             Try running it directly in a terminal, or use `mandible --doctor {tool}` \
             for a non-interactive report."
        );
    }

    // Startup does *no* extraction. Resolving the name on `PATH` is a
    // filesystem lookup with no subprocess spawn, so it stays here — it is
    // the one failure worth reporting on the command line rather than
    // inside a TUI the user then has to quit. Everything else, including
    // the root node's own `--help` probe, happens on the background warmer
    // once the first frame is already on screen.
    //
    // Blocking here is what made launching feel slow: extracting the root
    // synchronously cost ~1.1s for `gh` and ~0.7s for `docker` before a
    // single pixel was drawn, and the cobra-style tools where that matters
    // most are exactly the ones with the biggest trees.
    if resolved.path.is_none() {
        anyhow::bail!(
            "{tool:?} was not found on PATH. Run `mandible --doctor {tool}` for details on \
             what was tried."
        );
    }
    // Every probe runs inside this folder (spec §6 rule 8); without it the
    // TUI would open on an empty page with no reason given.
    if let Err(e) = mandible_extract::exec::scratch_root() {
        anyhow::bail!(
            "mandible runs each tool inside a private folder at ~/.cache/mandible and \
             could not create it: {e}. Check that HOME is set and writable, then try again."
        );
    }
    let stub = mandible_core::CommandNode::new(tool.clone(), mandible_core::Provenance::default());
    let mut app = app_runner::new_app(tool, stub, sink);
    app.print_selection = cli.print_selection;
    // Held as an intent rather than acted on: the tree is a bare stub until
    // the background root fill lands, so there is nothing to select yet
    // (spec §5.2 step 1, §5.4).
    app.requested_path = cli.requested_path();

    app_runner::run(app, sink, play_intro)
}

/// Make `mandible` resolve to the running binary, so its own page describes
/// this version and opens even when the binary is not installed.
fn put_this_binary_first_on_path() {
    let Ok(binary) = std::env::current_exe() else {
        return;
    };
    let rest = std::env::var_os("PATH").unwrap_or_default();
    let dirs = binary.parent().map(std::path::Path::to_path_buf);
    let dirs = dirs.into_iter().chain(std::env::split_paths(&rest));
    if let Ok(path) = std::env::join_paths(dirs) {
        std::env::set_var("PATH", path);
    }
}
