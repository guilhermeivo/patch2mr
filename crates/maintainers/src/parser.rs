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

use super::model::{
    Role,
    MaintainerEntry,
    MaintainersTable,
    MaintainersStats,
};

use std::hash::Hash;
use std::collections::{HashSet, HashMap};
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use git2::{Oid, Repository};
use glob::Pattern;

const MAINTAINERS_FILE: &str = "MAINTAINERS";

pub fn maintainers_dir<'a>() -> &'a str {
    &MAINTAINERS_FILE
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

fn slugify(value: &str) -> String {
    value
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn is_section_entry(value: &str) -> bool {
    matches!(value.as_bytes(), [b'A'..=b'Z', b':', ..])
}

/// Processing the MAINTAINERS file for the current version of git
fn process_maintainers_str<T: Role>(
    maintainers: &mut MaintainersTable<T>,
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
            if !is_section_entry(&line) && is_section_entry(&next_line) {
                // TODO: TODO: MAINTAINERS entry names may change over time.
                // Consider also comparing mailing list names, Git tree names,
                // etc.
                actual_key = Some(slugify(&line));
                let actual_maintainer = maintainers.0
                    .entry(actual_key.clone().unwrap())
                    .or_default();
                actual_maintainer.name = line.to_string();
            }
        }

        let Some(ak) = &actual_key else { continue };
        let Some(maintainer) = maintainers.0.get_mut(ak) else { continue };
        let Some((key, value)) = line.split_once(':') else { continue };

        maintainer.parse_entry(key, value.trim());
    }

    Ok(())
}

pub fn process_path<P: AsRef<Path>, T: Role>(
    path: P
) -> Result<MaintainersTable<T>, Box<dyn std::error::Error>> {
    let mut path: PathBuf = path.as_ref().to_path_buf();
    path.push(MAINTAINERS_FILE);

    let mut table = MaintainersTable::new();

    if let Ok(text) = fs::read_to_string(path) {
        process_maintainers_str(&mut table, &text)?;
    }

    Ok(table)
}

pub fn process_blobs<T: Role>(
    repo: &Repository,
    blobs: Vec<Oid>
) -> Result<MaintainersTable<T>, Box<dyn std::error::Error>> {
    let mut table = MaintainersTable::new();

    for blob in &blobs {
        let blob = repo.find_blob(*blob)?;
        let text = String::from_utf8_lossy(blob.content());
    
        process_maintainers_str(&mut table, &text)?;
    }

    Ok(table)
}

pub fn try_read<P: AsRef<Path>, T>(
    path: P
) -> Result<Option<MaintainersTable<T>>, Box<dyn std::error::Error>>
where
    T: Role + DeserializeOwned
{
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

impl<R: Role> MaintainersTable<R> {
    pub fn filter_by_list_impl(
        &mut self,
        lists: &mut Vec<String>,
        options: FilterListOptions
    ) -> MaintainersStats {
        let mut additional_lists = Vec::new();
        let mut extends_lists = Vec::new();
        lists.retain(|list_name| {
            let found = self.0.iter().find_map(|(_, maintainer)| {
                maintainer
                    .mailing_list
                    .iter()
                    .find(|ml| list_name == ml.addr.local_part.as_str())
                    .map(|_| maintainer)
            });
    
            if found.is_none() && !additional_lists.contains(list_name) {
                additional_lists.push(list_name.into());
            }

            if options.extends {
                if let Some(maintainer) = found {
                    for m in self.0.values() {
                        if m.name == maintainer.name {
                            continue;
                        }
                        for m_file in &m.files {
                            let m_file = m_file.to_str();
                            let m_pattern = Pattern::new(&m_file).unwrap();
    
                            for file in &maintainer.files {
                                if !m_pattern.matches(&file.to_str()) {
                                    continue;
                                }
    
                                for addr_spec in &m.mailing_list {
                                    let list = &addr_spec.addr.local_part;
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
        for (_, maintainer) in self.0.iter() {
            for ml in &maintainer.mailing_list {
                let found = lists
                    .iter()
                    .any(|list_name| list_name == &ml.addr.local_part);
    
                if !found && !missing_lists.contains(&ml.addr.local_part) {
                    missing_lists.push(ml.addr.local_part.clone());
                }
            }
        }
        for list in missing_lists.iter() {
            self.0.remove(list);
        }

        MaintainersStats::new(
            additional_lists,
            missing_lists,
        )
    }

    pub fn normalize_entries<T, K, V>(
        &mut self,
        mut get_list: impl FnMut(&mut MaintainerEntry<R>) -> &mut Vec<T>,
        mut extract: impl for<'a> FnMut(&'a mut T) -> (K, &'a mut V),
    ) where
        K: Eq + Hash,
        V: Clone
    {
        let mut latest = HashMap::new();
        for m in self.0.values_mut() {
            for item in get_list(m).iter_mut() {
                let (key, val) = extract(item);
                latest.insert(key, val.clone());
            }
        }

        for m in self.0.values_mut() {
            let list = get_list(m);
            let mut seen = HashSet::new();

            list.reverse();
            list.retain_mut(|item| {
                seen.insert(extract(item).0)
            });
            list.reverse();

            for item in list.iter_mut() {
                let (key, val) = extract(item);
                if let Some(newest) = latest.get(&key) {
                    *val = newest.clone();
                }
            }
        }
    }
}
