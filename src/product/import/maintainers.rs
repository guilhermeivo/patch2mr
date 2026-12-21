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

//! Processing of the MAINTAINERS file, typically found in the project's root
//! directory.
//!
//! For more information on how the data within this file is organized, please
//! refer to:
//!
//! Link: <https://docs.kernel.org/process/maintainers.html> [1]
//! Link: <https://www.kernel.org/doc/linux/MAINTAINERS> [2]

use crate::message_format::address::{AddrSpec, NameAddr};
use crate::message_format::uri::{UriString, Uri};
use crate::git::history::file_versions;

use std::collections::HashMap;
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use git2::Repository;

const MAINTAINERS_FILE: &str = "MAINTAINERS";

pub type MaintainersTable = HashMap<String, MaintainerEntry>;

/// Extracted from the MAINTAINERS file in the Linux tree [2]
#[derive(Serialize, Deserialize, Debug, Default)]
pub enum MaintainerStatus {
    // Someone is actually paid to look after this
    Supported,

    // Someone actually looks after it
    #[default]
    Maintained,

    // It has a maintainer but they don't have time to do much other than throw
    // the odd patch in.
    OddFixes,

    // No current maintainer.
    Orphan,

    // Old code. Something tagged obsolete generally means it has been replaced
    // by a better system and you should be using that.
    Obsolete,
}

impl FromStr for MaintainerStatus {
    type Err = ();

    fn from_str(input: &str) -> Result<MaintainerStatus, Self::Err> {
        match input.to_lowercase().replace(" ", "").as_str() {
            "supported"  => Ok(MaintainerStatus::Supported),
            "maintained"  => Ok(MaintainerStatus::Maintained),
            "oddfixes"  => Ok(MaintainerStatus::OddFixes),
            "orphan" => Ok(MaintainerStatus::Orphan),
            "obsolete" => Ok(MaintainerStatus::Obsolete),
            _ => Err(()),
        }
    }
}

/// Extracted from the MAINTAINERS file in the Linux tree [2]
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct MaintainerEntry {
    pub name: String,
    pub mail: Vec<NameAddr>,           // M:
    pub reviewer: Vec<NameAddr>,       // R:
    pub mailing_list: Vec<AddrSpec>,   // L:
    pub status: MaintainerStatus,      // S:
    pub webpage: Vec<UriString>,       // W:
    pub patchwork: Option<UriString>,  // Q:
    pub bugs: Option<UriString>,       // B:
    pub chat: Option<UriString>,       // C:
    pub documentation: Option<String>, // P:
    pub scm: Option<Uri>,              // T:
    pub files: Vec<PathBuf>,           // F:
    pub exclude_files: Vec<PathBuf>,   // X:
}

impl MaintainerEntry {
    pub fn parse_entry(&mut self, key: &str, value: &str) {
        match key.trim() {
            "M" => {
                let name_addr = NameAddr::new(value);

                if !self.mail.contains(&name_addr) {
                    self.mail.push(name_addr);
                }
            },
            "R" => {
                let name_addr = NameAddr::new(value);

                if !self.reviewer.contains(&name_addr) {
                    self.reviewer.push(name_addr);
                }
            },
            "L" => {
                let addr_spec = AddrSpec::new(value);

                if !self.mailing_list.contains(&addr_spec) {
                    self.mailing_list.push(addr_spec);
                }
            },
            "S" => {
                self.status = MaintainerStatus::from_str(value)
                    .unwrap_or_default()
            },
            "W" => {
                let webpage = value.to_string();

                if !self.webpage.contains(&webpage) {
                    self.webpage.push(webpage);
                }
            },
            "Q" => { self.patchwork = Some(value.to_string()) },
            "B" => { self.bugs = Some(value.to_string()) },
            "C" => { self.chat = Some(value.to_string()) },
            "P" => { self.documentation = Some(value.to_string()) },
            "T" => {
                let scm = value;
                let uri_string = scm.split_once(' ')
                    .map_or(scm, |(_, uri_string)| uri_string);

                self.scm = Some(Uri::new(uri_string))
            },
            "F" => {
                let files = value.into();

                if !self.files.contains(&files) {
                    self.files.push(files);
                }
            },
            "X" => {
                let files = value.into();

                if !self.exclude_files.contains(&files) {
                    self.exclude_files.push(files);
                }
            },
            _ => {}
        }
    }

    pub fn slugify(value: &str) -> String {
        value
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-")
    }

    pub fn is_section_entry(value: &str) -> bool {
        matches!(value.as_bytes(), [b'A'..=b'Z', b':', ..])
    }
}

/// Processing the MAINTAINERS file for the current version of git
fn process_maintainers_str(
    maintainers: &mut MaintainersTable,
    text: &str
) -> Result<(), Box<dyn std::error::Error>> {
    let mut lines = text.lines().peekable();
    let mut actual_key: Option<String> = None;

    while let Some(line) = lines.next() {
        if line.is_empty() || line.starts_with([' ', '\t']) {
            continue;
        }

        if let Some(next_line) = lines.peek() {
            // maintainer's title section
            // it could be the first section, or the start of a new one
            if !MaintainerEntry::is_section_entry(&line) &&
                MaintainerEntry::is_section_entry(&next_line)
            {
                actual_key = Some(MaintainerEntry::slugify(&line));
                let actual_maintainer = maintainers
                    .entry(actual_key.clone().unwrap())
                    .or_default();
                actual_maintainer.name = line.to_string();
            }
        }

        let Some(ak) = &actual_key else { continue };
        let Some(maintainer) = maintainers.get_mut(ak) else { continue };
        let Some((key, value)) = line.split_once(':') else { continue };

        maintainer.parse_entry(key, value.trim());
    }

    Ok(())
}

#[allow(dead_code)]
pub fn process_without_version<P: AsRef<Path>>(
    path: P
) -> Result<MaintainersTable, Box<dyn std::error::Error>> {
    let mut path: PathBuf = path.as_ref().to_path_buf();
    path.push(MAINTAINERS_FILE);

    let mut table = MaintainersTable::new();

    if let Ok(text) = fs::read_to_string(path) {
        process_maintainers_str(&mut table, &text)?;
    }

    Ok(table)
}

#[allow(dead_code)]
pub fn process<P: AsRef<Path>>(
    path: P
) -> Result<MaintainersTable, Box<dyn std::error::Error>> {
    let table = match Repository::open(&path) {
        Ok(repo) => {
            let versions = file_versions(&repo, MAINTAINERS_FILE)?;
        
            let mut table = MaintainersTable::new();
            for v in &versions {
                let blob = repo.find_blob(v.blob)?;
                let text = String::from_utf8_lossy(blob.content());
        
                process_maintainers_str(&mut table, &text)?;
            }

            table
        },
        Err(_) => process_without_version(path)?,
    };

    Ok(table)
}

pub fn save<P: AsRef<Path>>(
    output_path: P,
    table: &MaintainersTable
) -> Result<(), Box<dyn std::error::Error>> {
    let mut output_path: PathBuf = output_path.as_ref().to_path_buf();
    output_path.push("maintainers.json");

    let json_string = serde_json::to_string(&table)?;
    std::fs::write(output_path, json_string)?;

    Ok(())
}

pub fn try_read<P: AsRef<Path>>(
    path: P
) -> Result<Option<MaintainersTable>, Box<dyn std::error::Error>> {
    let mut path: PathBuf = path.as_ref().to_path_buf();
    path.push("maintainers.json");

    if !path.exists() {
        return Ok(None);
    }

    let file = fs::File::open(path)?;
    let reader = BufReader::new(file);
    let table = serde_json::from_reader(reader)?;

    Ok(Some(table))
}
