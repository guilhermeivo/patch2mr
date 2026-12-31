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

use regex::Regex;
use std::{env, fs, path::PathBuf};

const INDENTATION: &str = "   ";

fn main() {
    let readme = fs::read_to_string("README").unwrap();

    let definitions = Regex::new(r"^(\[(\d+)\])").unwrap();
    let references = Regex::new(r"\[(\d+)\]").unwrap();
    let equations = Regex::new(r"\((\d+)\)").unwrap();
    let admonitions = Regex::new(r"(?i)^(note|warning):\s*(.*)").unwrap();

    let mut out = String::new();
    let mut lines = readme.lines().peekable();

    while let Some(line) = lines.next() {
        if line.starts_with(INDENTATION) && out.ends_with("\n\n") {
            out.push_str("```text\n");

            let mut code = Some(line);
            while let Some(line) = code {
                let line = equations.replace_all(line, "");
                let line = line.trim_end();

                out.push_str(line.strip_prefix(INDENTATION).unwrap_or(&line));
                out.push('\n');

                code = lines.next_if(|next| next.starts_with(INDENTATION));
            }

            out.push_str("```");
        } else if let Some(caps) = admonitions.captures(line) {
            let kind = &caps[1];
            let first_line = &caps[2];

            out.push_str("<div class=\"warning\">\n\n");
            out.push_str(&format!("**{kind}:** {first_line}\n"));

            while let Some(next) = lines.next_if(|next| {
                !next.trim().is_empty()
            }) {
                let next = definitions.replace(next, "[^$2]:");
                let next = references.replace_all(&next, "[^$1]");
                out.push_str(next.trim_start());
                out.push('\n');
            }

            out.push_str("\n</div>");
        } else {
            let line = definitions.replace(line, "[^$2]:");
            let line = references.replace_all(&line, "[^$1]");

            out.push_str(&line);
        }

        out.push('\n');
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(out_dir.join("README"), out).unwrap();
    println!("cargo:rerun-if-changed=README");
}
