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

use crate::contribution::Contribution;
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

pub struct ConsoleExporter { }

impl ConsoleExporter {
    pub fn new() -> Self {
        Self { }
    }

    fn hyperlink(url: &str, text: &str) -> String {
        format!(
            "{OSC8_START}{url}\x1b\\{BOLD}{text}{RESET}{OSC8_END}"
        )
    }
    
    fn render(
        &self,
        contribution: &Contribution
    ) -> Result<String, Box<dyn std::error::Error>> {
        let mut out = String::new();
    
        writeln!(out, "{CYAN}{BOLD}Contribution{RESET}")?;
        writeln!(out, "{DIM} │{RESET}")?;
        writeln!(out, "{DIM} │ 'process{RESET}")?;
        writeln!(out, "{DIM} │{RESET}")?;
    
        for (i, revision) in contribution.iter_versions().enumerate() {
            let is_last_revision = i == contribution.len_versions() - 1;
            writeln!(
                out,
                " {DIM}{}─{RESET} {YELLOW}{BOLD}Revision (v{}){RESET}",
                if !is_last_revision {"├"} else {"└"},
                revision.get_version()
            )?;
            for (j, patch) in revision.iter().enumerate() {
                let link_lore = format!("https://lore.kernel.org/all/{}", patch.id);
                
                let is_last_patch = j == revision.len() - 1;
                let mut subject = String::new();
                write!(subject, "{} ", patch.prefix())?;
    
                let width = subject.len();
                let mut max_width = DEFAULT_TERMINAL_WIDTH
                    .saturating_sub(width + TREE_PREFIX_WIDTH);
                if patch.title.len() > max_width {
                    while max_width > 0 && !(patch.title.as_bytes()[max_width] as char).is_whitespace() {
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
                        if !is_last_revision {"│"} else {""},
                        if !is_last_patch {"│"} else {""},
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
                    if !is_last_revision {"│"} else {""},
                    if !is_last_patch {"├"} else {"└"},
                    subject
                )?;
            }
    
            if !is_last_revision {
                writeln!(out, " {DIM}│{RESET} ")?;
            }
        }
    
        Ok(out)
    }
}

impl Exporter for ConsoleExporter {
    type Error = Box<dyn std::error::Error>;

    fn export(
        &self,
        _: usize,
        contribution: &Contribution,
    ) -> Result<(), Self::Error> {
        let output = self.render(contribution)?;
        
        use std::io::Write;

        // TODO: This could be done outside the critical zone
        let stdout = std::io::stdout();
        let mut stdout = stdout.lock();

        stdout.write_all(output.as_bytes())?;
    
        Ok(())
    }
}
