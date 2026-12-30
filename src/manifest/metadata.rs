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

use std::path::Path;
use std::fs::File;

use serde::Serialize;
use git2::Repository;

#[derive(Serialize)]
pub struct ManifestMetadata {
    pub tree: TreeMetadata,
    pub mailing_lists: Vec<String>,
}

#[derive(Serialize)]
pub struct TreeMetadata {
    pub repository: String,
    pub head: String,
}

impl ManifestMetadata {
    pub fn new(repo: &Repository) -> Self {
        Self {
            tree: TreeMetadata::new(repo),
            mailing_lists: Vec::new(),
        }
    }

    pub fn add_lists(mut self, lists: Vec<String>) -> Self {
        self.mailing_lists.extend(lists);
        self
    }

    pub fn save(&self, dist: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let file = File::create(dist.join("manifest.json"))?;
        serde_json::to_writer_pretty(file, self)?;

        Ok(())
    }
}

impl TreeMetadata {
    pub fn new(repo: &Repository) -> Self {
        let remote = repo
            .find_remote("origin")
            .or_else(|_| repo.find_remote("upstream"))
            .or_else(|_| {
                let remotes = repo.remotes()?;
    
                let name = remotes
                    .iter()
                    .next()
                    .transpose()?
                    .flatten()
                    .ok_or_else(|| git2::Error::from_str("No remotes found"))?;
    
                repo.find_remote(name)
            });

        let commit = repo
            .head()
            .ok()
            .and_then(|head| {
                head.peel_to_commit().ok()
            })
            .map(|commit| commit.id().to_string())
            .unwrap_or_default();
        
        Self {
            repository: remote
                .ok()
                .and_then(|r| Some(r.url().unwrap_or("").to_owned()))
                .unwrap_or_default(),
            head: commit,
        }
    }
}
