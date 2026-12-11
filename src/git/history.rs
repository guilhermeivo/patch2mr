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

use std::collections::HashSet;
use std::path::Path;

use git2::{Repository, Oid, Sort};

#[derive(Debug)]
pub struct Version {
    pub commit: Oid,
    pub time: i64,
    pub blob: Oid,
}

pub fn file_versions(
    repo: &Repository,
    path: &str
) -> Result<Vec<Version>, git2::Error> {
    let mut walk = repo.revwalk()?;
    walk.push_head()?;
    walk.simplify_first_parent()?;
    walk.set_sorting(Sort::TIME | Sort::REVERSE)?;

    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for oid in walk {
        let commit = repo.find_commit(oid?)?;
        let Ok(entry) = commit.tree()?.get_path(Path::new(path)) else {
            continue;
        };

        if seen.insert(entry.id()) {
            out.push(Version {
                commit: commit.id(),
                time: commit.time().seconds(),
                blob: entry.id()
            });
        }
    }
    Ok(out)
}
