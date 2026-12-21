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

// deduplicate (cross-posts across multiple lists) and discard threads that
// lack a patch
pub fn get_patches_by_lists(
    per_file: Vec<Vec<Email>>
) -> Result<Vec<Email>, Box<dyn std::error::Error>> {
    // avoid creating a HashMap that contains a large struct
    let mut seen: HashSet<String> = HashSet::new();
    let mut patches: Vec<Email> = Vec::new();

    for v in per_file {
        for mm in v {
            if seen.insert(mm.id.clone()) {
                patches.push(mm);
            }
        }
    }
    drop(seen);
    let patch_threads: HashSet<String> = patches
        .iter()
        .filter(|x| x.types.contains(&EmailType::Patch))
        .map(|x| x.key.clone())
        .collect();
    patches.retain(|x| patch_threads.contains(&x.key));
    drop(patch_threads);
    patches.sort_unstable_by_key(|x| (x.date, x.file, x.row));
    patches.shrink_to_fit();

    Ok(patches)
}
