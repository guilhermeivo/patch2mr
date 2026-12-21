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

use super::email::{Email, EmailType};

use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub struct EmailIndex(pub usize);

impl EmailIndex {
    pub fn as_usize(&self) -> usize {
        self.0
    }
}

#[derive(Debug)]
pub struct Collection {
    pub emails: Vec<Email>,
    pub lists: Vec<Vec<EmailIndex>>,
}

/// Deduplicate cross-posts across multiple lists and retain only emails
/// belonging to threads that contain at least one patch.
pub fn build_collection(
    per_file: Vec<Vec<Email>>
) -> Result<Collection, Box<dyn std::error::Error>> {
    // avoid creating a HashMap that contains a large struct
    let mut seen: HashSet<String> = HashSet::new();
    let mut emails: Vec<Email> = Vec::new();
    let mut lists = Vec::new();

    for list_emails in per_file {
        for email in list_emails {
            if seen.insert(email.id.clone()) {
                emails.push(email);
            }
        }
    }
    drop(seen);
    let patch_threads: HashSet<String> = emails
        .iter()
        .filter(|x| x.types.contains(&EmailType::Patch))
        .map(|x| x.key.clone())
        .collect();
    emails.retain(|x| patch_threads.contains(&x.key));
    drop(patch_threads);
    emails.sort_unstable_by_key(|x| (x.date, x.file, x.row));
    emails.shrink_to_fit();

    emails.iter().enumerate().for_each(|(email_index, email)| {
        let index = email.file as usize;
        
        lists.resize_with(index + 1, Vec::new);
        lists[index].push(EmailIndex(email_index));
    });

    Ok(Collection {
        emails,
        lists,
    })
}
