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

use std::fmt;
use std::collections::HashMap;
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use git2::Repository;
use glob::Pattern;

const MAINTAINERS_FILE: &str = "MAINTAINERS";

pub type MaintainersTable = HashMap<String, MaintainerEntry>;

pub struct MaintainersStats {
    additional: Vec<String>,
    missing: Vec<String>
}

#[derive(Default)]
pub struct FilterListOptions {
    pub extends: bool,
}

#[macro_export]
macro_rules! filter_by_list {
    ($maintainers:expr, $lists:expr) => {
        $maintainers.filter_by_list_impl(
            $lists,
            $crate::product::import::maintainers::FilterListOptions::default(),
        )
    };

    ($maintainers:expr, $lists:expr, $options:expr) => {
        $maintainers.filter_by_list_impl($lists, $options)
    };
}

impl fmt::Display for MaintainersStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.additional.is_empty() {
            write!(
                f,
                "Additional lists dropped: {}.\n",
                self.additional
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )?;
        };

        if !self.missing.is_empty() {
            write!(f, "Missing lists: {}.\n", self.missing.join(", "))?;
        };

        Ok(())
    }
}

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

pub trait MaintainersExt {
    fn filter_by_list_impl(
        &mut self,
        lists: &mut Vec<String>,
        options: FilterListOptions
    ) -> MaintainersStats;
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

impl MaintainersExt for HashMap<String, MaintainerEntry> {
    fn filter_by_list_impl(
        &mut self,
        lists: &mut Vec<String>,
        options: FilterListOptions
    ) -> MaintainersStats {
        let mut additional_lists = Vec::new();
        let mut extends_lists = Vec::new();
        lists.retain(|list_name| {
            let found = self.iter().find_map(|(_, maintainer)| {
                maintainer
                    .mailing_list
                    .iter()
                    .find(|ml| list_name == ml.local_part.as_str())
                    .map(|_| maintainer)
            });
    
            if found.is_none() && !additional_lists.contains(list_name) {
                additional_lists.push(list_name.into());
            }

            if options.extends {
                if let Some(maintainer) = found {
                    for m in self.values() {
                        if m.name == maintainer.name {
                            continue;
                        }
                        for m_file in &m.files {
                            let m_file = m_file.to_str().unwrap();
                            let m_pattern = Pattern::new(&m_file).unwrap();
    
                            for file in &maintainer.files {
                                if !m_pattern.matches(&file.to_str().unwrap()) {
                                    continue;
                                }
    
                                for addr_spec in &m.mailing_list {
                                    let list = &addr_spec.local_part;
                                    if !extends_lists.contains(list) {
                                        extends_lists.push(list.clone());
                                    }
                                }
                            }
                        }
                    }
                }
            }
    
            found.is_some()
        });

        if options.extends {
            for list in extends_lists {
                if !lists.contains(&list) {
                    lists.push(list);
                }
            }
        }

        let mut missing_lists = Vec::new();
        for (_, maintainer) in self.iter() {
            for ml in &maintainer.mailing_list {
                let found = lists
                    .iter()
                    .any(|list_name| list_name == &ml.local_part);
    
                if !found && !missing_lists.contains(&ml.local_part) {
                    missing_lists.push(ml.local_part.clone());
                }
            }
        }
        for list in missing_lists.iter() {
            self.remove(list);
        }

        MaintainersStats {
            additional: additional_lists,
            missing: missing_lists,
        }
    }
}
