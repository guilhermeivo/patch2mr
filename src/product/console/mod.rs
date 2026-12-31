// Copyright (C) 2026  Guilherme Ivo bozi
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU General Public License as published by the Free Software
// Foundation, either version 3 of the License, or (at your option) any later
// version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT
// ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
// FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more
// details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use crate::contribution::{Contribution, ContributionState};
use crate::product::r#trait::Exporter;

use std::fmt::Write;

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";

const CYAN: &str = "\x1b[36m";
const YELLOW: &str = "\x1b[33m";
const WHITE: &str = "\x1b[37m";
const DIM: &str = "\x1b[2m";

const OSC8_START: &str = "\x1b]8;;";
const OSC8_END: &str = "\x1b]8;;\x1b\\";

const DEFAULT_TERMINAL_WIDTH: usize = 80;
const TREE_PREFIX_WIDTH: usize = 7;

#[derive(Default)]
pub enum ConsoleStyle {
    #[default]
    Default,
    Lore,
}

pub struct ConsoleExporter {
    style: ConsoleStyle,
}

impl ConsoleExporter {
    pub fn new(style: ConsoleStyle) -> Self {
        Self { style }
    }

    fn hyperlink(url: &str, text: &str) -> String {
        format!("{OSC8_START}{url}\x1b\\{BOLD}{text}{RESET}{OSC8_END}")
    }

    fn render(
        &self,
        contribution: &Contribution,
        state: &mut ContributionState,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let mut out = String::new();

        match self.style {
            ConsoleStyle::Default => {
                self.render_default(&mut out, contribution, state)
            }
            ConsoleStyle::Lore => {
                self.render_lore(&mut out, contribution, state)
            }
        }?;

        Ok(out)
    }

    fn render_default(
        &self,
        out: &mut String,
        contribution: &Contribution,
        _: &mut ContributionState,
    ) -> Result<(), Box<dyn std::error::Error>> {
        writeln!(out, "{CYAN}{BOLD}Contribution{RESET}")?;
        writeln!(out, "{DIM} │{RESET}")?;
        writeln!(out, "{DIM} │ 'process{RESET}")?;
        writeln!(out, "{DIM} │{RESET}")?;

        for (i, revision) in contribution.iter_versions().enumerate() {
            let is_last_revision = i == contribution.len_versions() - 1;
            writeln!(
                out,
                " {DIM}{}─{RESET} {YELLOW}{BOLD}Revision ({}){RESET}",
                if !is_last_revision { "├" } else { "└" },
                revision.get_version()
            )?;
            for (j, patch) in revision.iter().enumerate() {
                let link_lore = format!(
                    "https://lore.kernel.org/all/{}",
                    patch.id,
                )
                ;
                
                let is_last_patch = j == revision.len() - 1;
                let mut subject = String::new();
                write!(subject, "{} ", patch.prefix())?;

                let width = subject.len();
                let mut max_width = DEFAULT_TERMINAL_WIDTH
                    .saturating_sub(width + TREE_PREFIX_WIDTH);
                if patch.title.len() > max_width {
                    while max_width > 0
                        && !(patch.title.as_bytes()[max_width] as char)
                            .is_whitespace()
                    {
                        max_width -= 1;
                    }

                    let first = patch.title[..max_width].trim();
                    let rest = patch.title[max_width..].trim();

                    write!(
                        subject,
                        "{WHITE}{}{RESET}\n",
                        Self::hyperlink(&link_lore, first)
                    )?;
                    write!(
                        subject,
                        " {DIM}{}{RESET}   {DIM}{}{RESET}  {:width$}{WHITE}{}{RESET}",
                        if !is_last_revision { "│" } else { "" },
                        if !is_last_patch { "│" } else { "" },
                        " ",
                        Self::hyperlink(&link_lore, rest)
                    )?;
                } else {
                    write!(
                        subject,
                        "{WHITE}{}{RESET}",
                        Self::hyperlink(&link_lore, &patch.title)
                    )?;
                }

                writeln!(
                    out,
                    " {DIM}{}{RESET}   {DIM}{}─{RESET} {}",
                    if !is_last_revision { "│" } else { "" },
                    if !is_last_patch { "├" } else { "└" },
                    subject
                )?;
            }

            if !is_last_revision {
                writeln!(out, " {DIM}│{RESET} ")?;
            }
        }

        Ok(())
    }

    fn render_lore(
        &self,
        out: &mut String,
        contribution: &Contribution,
        state: &mut ContributionState,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(cover_letter) = contribution
            .last_version()?
            .cover_letter()
        {
            writeln!(out, "{}", cover_letter.key)?;
        }
        for revision in contribution.iter_versions() {
            let base_commit: String = state
                .base_commit(contribution, &revision.get_version())?
                .and_then(|oid| Some(oid.to_string()))
                .unwrap_or_default()
                .chars()
                .take(12)
                .collect();
            let head_commit: String = state
                .head_commit(contribution, &revision.get_version())?
                .and_then(|oid| Some(oid.to_string()))
                .unwrap_or_default()
                .chars()
                .take(12)
                .collect();

            let diff = format!("{}..{}", base_commit, head_commit);
            writeln!(
                out,
                "Thread overview: {}+ messages ({})",
                revision.len_all(),
                diff
            )?;
            for (j, patch) in revision.iter_all().enumerate() {
                let date = chrono::DateTime::from_timestamp_micros(patch.date)
                    .unwrap_or_default()
                    .format("%Y-%m-%d %_H:%M")
                    .to_string();

                let title = match revision.get(j.wrapping_sub(1)) {
                    Some(last_patch) if last_patch.title == patch.title => "\"",
                    _ => &patch.title,
                };

                write!(
                    out,
                    "{} {}{} {}",
                    date,
                    if j == 0 { "" } else { "` " },
                    patch.prefix(),
                    title
                )?;
                if let Some(display_name) = &patch.from.display_name {
                    write!(out, " {}", display_name)?;
                }
                writeln!(out)?;
            }
        }
        writeln!(out)?;

        Ok(())
    }
}

impl Exporter for ConsoleExporter {
    type Error = Box<dyn std::error::Error>;

    fn export(
        &self,
        _: usize,
        contribution: &Contribution,
        state: &mut ContributionState,
    ) -> Result<(), Self::Error> {
        let output = self.render(contribution, state)?;

        use std::io::Write;

        // TODO: This could be done outside the critical zone
        let stdout = std::io::stdout();
        let mut stdout = stdout.lock();

        stdout.write_all(output.as_bytes())?;

        Ok(())
    }
}
