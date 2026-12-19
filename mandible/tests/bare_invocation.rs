//! What `mandible` alone does, checked at the process boundary because
//! that is where the answer lives: which stream the text lands on and what
//! the exit status is are properties of the program, not of a function.

use std::process::Command;

fn mandible() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mandible"))
}

/// Bare `mandible` is a usage error like any other: a short message on
/// stderr, status 2, and nothing on stdout, which may belong to a script.
#[test]
fn a_bare_invocation_is_a_short_usage_error() {
    let out = mandible().output().expect("failed to run mandible");

    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty(), "stdout must stay empty");
    let stderr = String::from_utf8_lossy(&out.stderr);
    for expected in ["no tool given", "Usage: mandible", "try '--help'"] {
        assert!(stderr.contains(expected), "{expected:?} in {stderr:?}");
    }
    assert!(!stderr.contains("--doctor"), "no option list: {stderr:?}");
}

/// Both spellings print one page, and the contributor options stay out of it.
#[test]
fn short_and_long_help_are_the_same_page() {
    let page = |flag| mandible().arg(flag).output().expect("failed to run").stdout;
    let short = page("-h");
    assert_eq!(short, page("--help"));
    let text = String::from_utf8_lossy(&short);
    assert!(text.contains("--doctor"), "{text}");
    assert!(!text.contains("--review"), "{text}");
    assert!(
        text.lines().all(|line| line.chars().count() <= 80),
        "{text}"
    );
}

/// Asking for help is a success on stdout, so it can be piped.
#[test]
fn asking_for_help_still_succeeds_on_stdout() {
    for flag in ["-h", "--help"] {
        let out = mandible().arg(flag).output().expect("failed to run");
        assert!(out.status.success(), "{flag} should exit zero");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains("Usage: mandible"),
            "{flag} prints help on stdout: {stdout:?}"
        );
        assert!(
            out.stderr.is_empty(),
            "{flag}: stderr must stay empty, got {:?}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// mandible's own page is read with the rules of the library it is built
/// with, not of one whose marker it carries to recognise other tools.
#[test]
fn mandible_recognises_its_own_library() {
    let out = mandible()
        .args(["--doctor", "mandible"])
        .output()
        .expect("failed to run");
    let report = String::from_utf8_lossy(&out.stdout);
    assert!(report.contains("clap (v3/v4) (from artifact)"), "{report}");
}
