//! Command-line argument parsing.

use crate::shell_init::ShellInit;
use clap::{Parser, ValueHint};
use std::path::PathBuf;

// Each option's help is one plain line, so `-h` and `--help` print the same
// page. The long text is `packaging/mandible.1`; a test keeps the two in step.
#[derive(Parser, Debug)]
#[command(name = "mandible", version)]
#[command(
    about = "Browse any command-line tool's help as a tree",
    after_help = "See 'man mandible' for details, or https://github.com/AS-FOSS/mandible/wiki"
)]
#[command(group(clap::ArgGroup::new("diagnostic").args(["doctor", "report"]).multiple(true)))]
pub struct Cli {
    /// Tool to open, such as git
    #[arg(value_hint = ValueHint::CommandName)]
    pub tool: Option<String>,

    /// Subcommand to open at, such as 'remote add'
    #[arg(value_name = "SUBCOMMAND")]
    pub subcommand: Vec<String>,

    /// Show what mandible understood of a tool
    #[arg(long, value_name = "TOOL", value_hint = ValueHint::CommandName)]
    pub doctor: Option<String>,

    // An option, not a `report` subcommand: `mandible report` already means
    // "open the tool named report".
    /// Print a bug report to paste into an issue
    #[arg(long, value_name = "TOOL", value_hint = ValueHint::CommandName)]
    pub report: Option<String>,

    /// Let --doctor and --report wait past 30 seconds
    #[arg(long, requires = "diagnostic")]
    pub no_timeout: bool,

    /// Make Enter print the selected command and exit
    #[arg(long, conflicts_with_all = ["doctor", "report", "review", "completions", "shell_init"])]
    pub print_selection: bool,

    /// Print the Ctrl-X m key binding for bash or zsh
    #[arg(long, value_name = "SHELL", hide_possible_values = true)]
    pub shell_init: Option<ShellInit>,

    /// Print completions for bash, zsh, fish and others
    #[arg(long, value_name = "SHELL", hide_possible_values = true)]
    pub completions: Option<clap_complete::Shell>,

    /// Run even as root
    #[arg(long)]
    pub allow_root: bool,

    /// Judge the tools of an audit batch, one after another
    #[arg(long, value_name = "SEED", hide = true)]
    pub review: Option<u64>,

    /// Folder that holds the audit batches
    #[arg(long, default_value = "audit", hide = true)]
    pub audit_dir: PathBuf,
}

impl Cli {
    /// The tool name this invocation is ultimately about, whether given as
    /// the positional argument, as `--doctor`'s value, or as `--report`'s
    /// value. `--report` is checked first: if both diagnostic flags are
    /// somehow given together, the more specific ask (a bug report) wins
    /// over the plainer diagnostic dump.
    pub fn target_tool(&self) -> Option<&str> {
        self.report
            .as_deref()
            .or(self.doctor.as_deref())
            .or(self.tool.as_deref())
    }

    /// The cap the diagnostics run their probes under: the standard one,
    /// or none with `--no-timeout`.
    pub fn diagnostic_limit(&self) -> Option<std::time::Duration> {
        if self.no_timeout {
            None
        } else {
            Some(mandible_extract::exec::EXTRACT_LIMIT)
        }
    }

    /// The full node path this invocation asks to open — the tool name
    /// followed by [`Self::subcommand`] — or `None` when no subcommand was
    /// given (`mandible git`, which opens at the root like it always has).
    pub fn requested_path(&self) -> Option<Vec<String>> {
        if self.subcommand.is_empty() {
            return None;
        }
        let tool = self.tool.as_deref()?;
        let mut path = vec![tool.to_string()];
        path.extend(self.subcommand.iter().cloned());
        Some(path)
    }

    /// The refusal for the one combination no mode can honour: extra words
    /// alongside a whole-tool diagnostic.
    ///
    /// A subcommand path addresses one node of one tool's tree, which is a
    /// thing only the TUI has. `--doctor`/`--report` take their tool as the
    /// flag's own value, so **every** positional beside them is extra — with
    /// `--doctor cargo clippy`, clap binds `clippy` to the tool positional
    /// and the diagnostic still describes `cargo`.
    ///
    /// Said plainly rather than dropped. Before a path was accepted at all
    /// this combination was a parse error, and silently ignoring it now
    /// would print a report about `cargo` to a reader who believes they
    /// asked about `cargo clippy` — trading a clear refusal for a confidently
    /// mislabelled answer.
    pub fn subcommand_path_conflict(&self) -> Option<String> {
        if self.doctor.is_none() && self.report.is_none() {
            return None;
        }
        let stray: Vec<&str> = self
            .tool
            .as_deref()
            .into_iter()
            .chain(self.subcommand.iter().map(String::as_str))
            .collect();
        if stray.is_empty() {
            return None;
        }
        let words = stray.join(" ");
        let tool = self.target_tool().unwrap_or_default();
        Some(format!(
            "--doctor and --report take a tool name only; drop {words:?} or run \
             `mandible {tool} {words}` for the interactive tree"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    use std::collections::BTreeSet;

    /// The man page and the program list the same options, in both
    /// directions, hidden ones included.
    #[test]
    fn the_man_page_documents_every_option_and_no_other() {
        let page = concat!(env!("CARGO_MANIFEST_DIR"), "/../packaging/mandible.1");
        let page = std::fs::read_to_string(page).expect("packaging/mandible.1");
        let mut documented = BTreeSet::new();
        for entry in page.split("\n.TP\n").skip(1) {
            let tag = entry.lines().next().unwrap_or_default().replace("\\-", "-");
            for word in tag.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
                if let Some(name) = word.strip_prefix("--") {
                    documented.insert(name.to_string());
                }
            }
        }
        let mut command = Cli::command();
        command.build();
        let accepted: BTreeSet<String> = command
            .get_arguments()
            .filter_map(|arg| arg.get_long().map(str::to_string))
            .collect();
        assert_eq!(documented, accepted);
    }

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(std::iter::once("mandible").chain(args.iter().copied()))
            .expect("should parse")
    }

    /// Issue #70: `cargo clippy` is a real command that `cargo --help` never
    /// lists, and mandible used to refuse the words outright with
    /// "unexpected argument 'clippy' found".
    #[test]
    fn a_subcommand_path_parses_into_tool_and_words() {
        let cli = parse(&["cargo", "clippy"]);
        assert_eq!(cli.tool.as_deref(), Some("cargo"));
        assert_eq!(cli.subcommand, vec!["clippy".to_string()]);
        assert_eq!(
            cli.requested_path(),
            Some(vec!["cargo".to_string(), "clippy".to_string()])
        );
    }

    #[test]
    fn several_words_nest_in_order() {
        let cli = parse(&["git", "remote", "add"]);
        assert_eq!(
            cli.requested_path(),
            Some(vec![
                "git".to_string(),
                "remote".to_string(),
                "add".to_string()
            ])
        );
    }

    #[test]
    fn a_bare_tool_requests_no_path() {
        assert!(parse(&["git"]).requested_path().is_none());
    }

    /// A path alongside a whole-tool diagnostic is refused, never dropped:
    /// silently ignoring it reports on `cargo` while the reader believes
    /// they asked about `cargo clippy`. This was a parse error before a path
    /// was accepted at all, and must not become a mislabelled answer.
    #[test]
    fn a_path_alongside_a_whole_tool_diagnostic_is_refused() {
        let refusal = parse(&["--doctor", "cargo", "clippy"])
            .subcommand_path_conflict()
            .expect("must refuse rather than drop the words");
        assert!(refusal.contains("clippy"), "{refusal}");
        assert!(parse(&["--report", "cargo", "clippy"])
            .subcommand_path_conflict()
            .is_some());
        // One stray word is as wrong as two: `--doctor cargo clippy` binds
        // `clippy` to the tool positional, and the report is still `cargo`'s.
        assert!(parse(&["--doctor", "cargo", "clippy"])
            .subcommand
            .is_empty());
    }

    #[test]
    fn no_timeout_goes_with_a_diagnostic_and_nothing_else() {
        assert!(parse(&["--doctor", "git", "--no-timeout"]).no_timeout);
        assert!(parse(&["--report", "git", "--no-timeout"]).no_timeout);
        assert!(!parse(&["--doctor", "git"]).no_timeout);
        assert!(Cli::try_parse_from(["mandible", "git", "--no-timeout"]).is_err());
    }

    #[test]
    fn no_timeout_lifts_the_cap_the_diagnostics_run_under() {
        let standard = parse(&["--doctor", "git"]).diagnostic_limit();
        assert_eq!(standard, Some(std::time::Duration::from_secs(30)));
        assert_eq!(
            parse(&["--doctor", "git", "--no-timeout"]).diagnostic_limit(),
            None
        );
        assert_eq!(
            parse(&["--report", "git", "--no-timeout"]).diagnostic_limit(),
            None
        );
    }

    #[test]
    fn the_ordinary_forms_conflict_with_nothing() {
        assert!(parse(&["cargo", "clippy"])
            .subcommand_path_conflict()
            .is_none());
        assert!(parse(&["--doctor", "cargo"])
            .subcommand_path_conflict()
            .is_none());
    }
}
