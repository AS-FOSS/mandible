//! A command section may hold option rows among its commands. Those rows end
//! the command chain, so the next section beside it (`manage certificates:`)
//! takes it up again. `docs/shapes.md` S-291, `corpus/certbot/2.9.0`.

use super::*;

/// The `…:` heading the commands being read sit under, and whether option
/// rows have appeared inside its section.
#[derive(Default)]
pub(super) struct CommandSection {
    indent: Option<usize>,
    holds_options: bool,
}

impl CommandSection {
    /// Record a flags block read while commands were being listed.
    pub(super) fn options_met(&mut self, in_command_mode: bool) {
        self.holds_options |= in_command_mode && self.indent.is_some();
    }

    /// True when `heading` opens a further command section: it sits beside
    /// one that held option rows and its rows are all described commands.
    /// Any other `…:` heading at that level closes the section.
    pub(super) fn resumes(&mut self, heading: &Heading, lines: &[&str], first_row: usize) -> bool {
        let beside = heading.heading.ends_with(':')
            && self.indent.is_some_and(|at| heading.heading_indent <= at);
        if !beside {
            return false;
        }
        let resumes = self.holds_options && all_described_commands(lines, first_row);
        if !resumes {
            *self = CommandSection::default();
        }
        resumes
    }

    /// Record that `heading` listed commands.
    pub(super) fn listed_commands(&mut self, heading: &Heading) {
        if heading.heading.ends_with(':') {
            self.indent = Some(heading.heading_indent);
        }
    }
}

/// [`emit_heading_block`] for a heading with rows beneath it, with the
/// command section it may open, resume or close.
pub(super) fn emit_indented_block(
    inp: &BodyInput,
    tool_name: Option<&str>,
    heading: &Heading,
    first_row: usize,
    st: &mut BodyScan,
) -> usize {
    if !st.in_ignorable_section {
        root_prose::relocate_heading_sentence(inp.lines, heading.heading_idx, st.result);
    }
    st.command_mode |= st.section.resumes(heading, inp.lines, first_row);
    let before = st.result.subcommands.len();
    let end = emit_heading_block(inp, tool_name, heading, first_row, st);
    if st.result.subcommands.len() > before {
        st.section.listed_commands(heading);
    }
    end
}

/// True when the block opening at `lines[at]`, up to a blank line, is two or
/// more rows at one indent, each a command name and its text.
fn all_described_commands(lines: &[&str], at: usize) -> bool {
    let block: Vec<&str> = lines[at..]
        .iter()
        .copied()
        .take_while(|l| !l.trim().is_empty())
        .collect();
    let indent = block.first().map_or(0, |l| leading_whitespace(l));
    block.len() >= 2
        && block.iter().all(|l| {
            let row = l.trim_start();
            leading_whitespace(l) == indent
                && find_description_gap(row)
                    .is_some_and(|gap| is_command_name_shaped(row[..gap].trim_end()))
        })
}
