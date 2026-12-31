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

use rfc::message_format::address::{AddrSpec, NameAddr};
use rfc::uri::{Uri, UriString};

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(bound(deserialize = "T: DeserializeOwned"))]
pub struct MaintainersTable<T: Role>(pub HashMap<String, MaintainerEntry<T>>);

impl<T: Role> MaintainersTable<T> {
    pub fn new() -> Self {
        Self(HashMap::default())
    }
}

pub struct MaintainersStats {
    additional: Vec<String>,
    missing: Vec<String>,
}

impl MaintainersStats {
    pub fn new(additional: Vec<String>, missing: Vec<String>) -> Self {
        Self {
            additional,
            missing,
        }
    }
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
            "supported" => Ok(MaintainerStatus::Supported),
            "maintained" => Ok(MaintainerStatus::Maintained),
            "oddfixes" => Ok(MaintainerStatus::OddFixes),
            "orphan" => Ok(MaintainerStatus::Orphan),
            "obsolete" => Ok(MaintainerStatus::Obsolete),
            _ => Err(()),
        }
    }
}

impl fmt::Display for MaintainerStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MaintainerStatus::Supported => write!(f, "supported"),
            MaintainerStatus::Maintained => write!(f, "maintained"),
            MaintainerStatus::OddFixes => write!(f, "oddfixes"),
            MaintainerStatus::Orphan => write!(f, "orphan"),
            MaintainerStatus::Obsolete => write!(f, "obsolete"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct FilePattern(String);

impl From<&str> for FilePattern {
    fn from(s: &str) -> Self {
        Self(s.to_owned())
    }
}

impl From<String> for FilePattern {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl FilePattern {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn to_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for FilePattern {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct NamePattern(String);

#[derive(Serialize, Deserialize, Debug)]
pub struct ContentPattern(String);

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct ListRef {
    pub addr: AddrSpec,
    pub note: Option<String>,
}

/// Defines the role associated with a source control management (SCM) tree.
///
/// # Examples
///
/// A project may define its own set of SCM tree roles:
///
/// ```rust
/// # use maintainers::Role;
/// # use serde::{Deserialize, Serialize};
/// #
/// #[derive(Serialize, Deserialize, Debug, Default, PartialEq)]
/// enum ProjectRole {
///     #[default]
///     Development,
///     Integration,
///     Maintenance,
/// }
///
/// impl Role for ProjectRole {}
/// ```
pub trait Role:
    std::fmt::Debug + Serialize + DeserializeOwned + Default + PartialEq
{
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(bound(deserialize = "T: DeserializeOwned"))]
pub struct TreeRef<T: Role> {
    pub uri: Uri,
    pub branch: Option<String>,
    pub role: T,
}

/// Extracted from the MAINTAINERS file in the Linux tree [2]
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(bound(deserialize = "T: DeserializeOwned"))]
pub struct MaintainerEntry<T: Role> {
    pub name: String,
    pub mail: Vec<NameAddr>,                   // M:
    pub reviewer: Vec<NameAddr>,               // R:
    pub mailing_list: Vec<ListRef>,            // L:
    pub status: MaintainerStatus,              // S:
    pub webpage: Vec<UriString>,               // W:
    pub patchwork: Option<UriString>,          // Q:
    pub bugs: Option<UriString>,               // B:
    pub chat: Option<UriString>,               // C:
    pub documentation: Option<String>,         // P:
    pub scm: Vec<TreeRef<T>>,                  // T:
    pub files: Vec<FilePattern>,               // F:
    pub exclude_files: Vec<FilePattern>,       // X:
    pub name_patterns: Vec<NamePattern>,       // N:
    pub content_patterns: Vec<ContentPattern>, // K:
}

impl<T: Role> MaintainerEntry<T> {
    pub fn parse_entry(&mut self, key: &str, value: &str) {
        match key.trim() {
            "M" => {
                let name_addr = NameAddr::new(value);

                if !self.mail.contains(&name_addr) {
                    self.mail.push(name_addr);
                }
            }
            "R" => {
                let name_addr = NameAddr::new(value);

                if !self.reviewer.contains(&name_addr) {
                    self.reviewer.push(name_addr);
                }
            }
            "L" => {
                let (addr, notes) = value.split_once(' ')
                    .unwrap_or((value, ""));
                let addr_spec = AddrSpec::new(addr);
                let list_ref = ListRef {
                    addr: addr_spec,
                    note: if notes.is_empty() {
                        None
                    } else {
                        Some(
                            notes
                                .trim_start_matches('(')
                                .trim_end_matches(')')
                                .to_string()
                        )
                    },
                };

                if !self.mailing_list.contains(&list_ref) {
                    self.mailing_list.push(list_ref);
                }
            }
            "S" => {
                self.status = MaintainerStatus::from_str(value)
                    .unwrap_or_default()
            }
            "W" => {
                let webpage = value.to_string();

                if !self.webpage.contains(&webpage) {
                    self.webpage.push(webpage);
                }
            }
            "Q" => self.patchwork = Some(value.to_string()),
            "B" => self.bugs = Some(value.to_string()),
            "C" => self.chat = Some(value.to_string()),
            "P" => self.documentation = Some(value.to_string()),
            "T" => {
                let scm = value;
                let uri_string = scm
                    .split_once(' ')
                    .map_or(scm, |(_, uri_string)| uri_string);

                let uri = Uri::new(uri_string);
                let tree_ref = TreeRef {
                    uri: uri.clone(),
                    branch: if !&uri.fragment.is_empty() {
                        Some(uri.fragment)
                    } else {
                        None
                    },
                    role: T::default(),
                };

                if !self.scm.contains(&tree_ref) {
                    self.scm.push(tree_ref);
                }
            }
            "F" => {
                let files = value.into();

                if !self.files.contains(&files) {
                    self.files.push(files);
                }
            }
            "X" => {
                let files = value.into();

                if !self.exclude_files.contains(&files) {
                    self.exclude_files.push(files);
                }
            }
            _ => {}
        }
    }
}

impl<T: Role> fmt::Display for MaintainerEntry<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.name)?;
        for mail in self.mail.iter() {
            writeln!(f, "M: {}", mail)?;
        }
        for reviewer in self.reviewer.iter() {
            writeln!(f, "R: {}", reviewer)?;
        }
        for mailing_list in self.mailing_list.iter() {
            write!(f, "L: {}", mailing_list.addr)?;
            if let Some(note) = &mailing_list.note {
                if !note.is_empty() {
                    write!(f, " ({})", note)?;
                }
            };
            writeln!(f, "")?;
        }
        writeln!(f, "S: {}", self.status)?;
        for webpage in self.webpage.iter() {
            writeln!(f, "W: {}", webpage)?;
        }
        if let Some(patchwork) = &self.patchwork {
            writeln!(f, "Q: {}", patchwork)?;
        }
        if let Some(bugs) = &self.bugs {
            writeln!(f, "B: {}", bugs)?;
        }
        if let Some(chat) = &self.chat {
            writeln!(f, "C: {}", chat)?;
        }
        if let Some(documentation) = &self.documentation {
            writeln!(f, "P: {}", documentation)?;
        }
        for scm in self.scm.iter() {
            let mut uri = scm.uri.clone();
            uri.fragment = String::new();
            write!(f, "T: {}", uri)?;
            if let Some(branch) = &scm.branch {
                write!(f, "#{}", branch)?;
            }
            writeln!(f, "")?;
        }
        for files in self.files.iter() {
            writeln!(f, "F: {}", files.0)?;
        }
        for exclude in self.exclude_files.iter() {
            writeln!(f, "X: {}", exclude.0)?;
        }
        write!(f, "")
    }
}
