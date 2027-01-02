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

//! Processes and organizes software contributions by grouping all revisions,
//! patch series, related email threads, discussions, and commits into a unified
//! contribution history.
//!
//! Example:
//!
//!```text
//! Contribution
//!  |
//!  | 'process
//!  |
//!  +- Revision (v1)
//!  |   +- Patch Series
//!  |   |   +- [PATCH v1 1/3] ...
//!  |   |   +- [PATCH v1 2/3] ...
//!  |   |   +- [PATCH v1 3/3] ...
//!  |   |
//!  |   +- Email Thread
//!  |       +- Original email (if [PATCH] is included, it is called a Patch
//!  |       |  Thread)
//!  |       |
//!  |   (replies)
//!  |       |
//!  |       +- Re: [PATCH v1 0/3] ...
//!  |       +- Re: [PATCH v1 2/3] ...
//!  |
//!  +- Revision (v2)
//!  |   +- Patch Series
//!  |   +- Email Thread
//!  |
//!  +- Revision (v3)
//!  |   +- Patch Series
//!  |   +- Email Thread
//!  |
//!  +- Request a pull from other trees (optional)
//!      |
//!      | 'product
//!      |
//!      +- Final commits (Git history)
//!```

mod collection;
pub mod email;
pub mod patch;
pub mod patch_series;
pub mod revision;

use std::collections::HashMap;

pub use collection::Collection;
use email::Email;
use patch_series::PatchSeries;
use revision::SeriesIndex;

use git2::{Diff, Error, Oid};

#[derive(Debug)]
pub struct Contribution<'a> {
    collection: &'a Collection<'a>,
}

#[derive(Default)]
pub struct ContributionState {
    pub base_commit: HashMap<SeriesIndex, Oid>,
    pub head_commit: HashMap<SeriesIndex, Oid>,
}

pub struct SeriesView<'a> {
    pub series: &'a PatchSeries,
    collection: &'a Collection<'a>,
}

pub fn diff<'a>(
    collection: &'a Collection<'a>,
    patch: &Email,
) -> Result<Diff<'a>, Error> {
    let buffer = collection
        .bodies
        .get(&(patch.file, patch.row))
        .map(String::as_str)
        .unwrap_or("");

    Diff::from_buffer(buffer.as_bytes())
}

impl<'a> Contribution<'a> {
    pub fn new(collection: &'a Collection) -> Self {
        Self { collection }
    }

    fn parse_version(
        &self,
        version: &str,
    ) -> Result<usize, Box<dyn std::error::Error>> {
        let version_index = self
            .iter_versions()
            .enumerate()
            .find(|(_, series)| series.get_version() == version);

        if let Some(version_index) = version_index {
            return Ok(version_index.0);
        }

        // fallback
        let version = version
            .strip_prefix('v')
            .unwrap_or(version)
            .parse::<usize>()?;

        if version == 0 {
            return Err("Version must be greater than zero.".into());
        }

        Ok(version - 1)
    }

    fn series_view(&self, index: usize) -> SeriesView<'_> {
        SeriesView {
            series: &self.collection.series[index],
            collection: self.collection,
        }
    }

    pub fn iter_versions(&self) -> impl Iterator<Item = SeriesView<'_>> {
        self.collection
            .revision_index
            .iter()
            .map(|&series_index| self.series_view(series_index.as_usize()))
    }

    pub fn len_versions(&self) -> usize {
        self.collection.revision_index.indices.len()
    }

    fn series_index(
        &self,
        version: &str,
    ) -> Result<&SeriesIndex, Box<dyn std::error::Error>> {
        let index = self.parse_version(version)?;

        let series_index = self
            .collection
            .revision_index
            .get(index)
            .ok_or(format!("Version not found (version {}).", index + 1))?;

        Ok(series_index)
    }

    pub fn version(
        &self,
        version: &str,
    ) -> Result<SeriesView<'_>, Box<dyn std::error::Error>> {
        let series_index = self.series_index(version)?;

        Ok(self.series_view(series_index.as_usize()))
    }

    pub fn first_version(
        &self,
    ) -> Result<SeriesView<'_>, Box<dyn std::error::Error>> {
        let &index = self
            .collection
            .revision_index
            .first()
            .ok_or("No revisions available.")?;

        Ok(self.series_view(index.as_usize()))
    }

    pub fn last_version(
        &self,
    ) -> Result<SeriesView<'_>, Box<dyn std::error::Error>> {
        let &index = self
            .collection
            .revision_index
            .last()
            .ok_or("No revisions available.")?;

        Ok(self.series_view(index.as_usize()))
    }

    pub fn iter_patches(
        &self,
        version: &str,
    ) -> Result<
        impl Iterator<Item = (&Email, Diff<'_>)>,
        Box<dyn std::error::Error>,
    > {
        let series_index = self.series_index(version)?;

        let series = &self.collection.series[series_index.as_usize()];

        let iter = series.patches.iter().filter_map(|&patch_index| {
            let patch = &self.collection.emails[patch_index.as_usize()];
            let diff = diff(self.collection, patch).ok()?;

            Some((patch, diff))
        });

        Ok(iter)
    }

    pub fn body(&self, patch: &Email) -> &str {
        let raw_patch = self
            .collection
            .bodies
            .get(&(patch.file, patch.row))
            .map(String::as_str)
            .unwrap_or("");

        let (header_and_msg, _) = raw_patch
            .split_once("\n---\n")
            .unwrap_or((raw_patch, ""));

        header_and_msg
    }

    pub fn diff(&self, patch: &Email) -> Result<Diff<'_>, Error> {
        diff(self.collection, patch)
    }

    pub fn body_html(&self, patch: &Email) -> String {
        self.body(patch).replace('\n', "<br/>")
    }

    pub fn key(&self) -> &String {
        &self
            .first_version()
            .and_then(|s| Ok(s.cover_letter().unwrap()))
            .unwrap().key
    }
}

impl ContributionState {
    pub fn base_commit(
        &mut self,
        contribution: &Contribution,
        version: &str,
    ) -> Result<Option<&Oid>, Box<dyn std::error::Error>> {
        let series_index = contribution.series_index(version)?;

        Ok(self.base_commit.get(&series_index))
    }

    pub fn head_commit(
        &mut self,
        contribution: &Contribution,
        version: &str,
    ) -> Result<Option<&Oid>, Box<dyn std::error::Error>> {
        let series_index = contribution.series_index(version)?;

        Ok(self.head_commit.get(&series_index))
    }

    pub fn set_base_commit(
        &mut self,
        contribution: &Contribution,
        version: &str,
        oid: Oid,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let series_index = contribution.series_index(version)?;

        self.base_commit.insert(*series_index, oid);

        Ok(())
    }

    pub fn set_head_commit(
        &mut self,
        contribution: &Contribution,
        version: &str,
        oid: Oid,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let series_index = contribution.series_index(version)?;

        self.head_commit.insert(*series_index, oid);

        Ok(())
    }
}

impl<'a> SeriesView<'a> {
    pub fn get(&self, index: usize) -> Option<&'a Email> {
        let &patch_index = self.series.patches.get(index)?;
        self.collection.emails.get(patch_index.as_usize())
    }

    pub fn cover_letter(&self) -> Option<&'a Email> {
        self.series.cover_letter(self.collection.emails)
    }

    pub fn is_rfc(&self) -> bool {
        self.series.is_rfc
    }

    pub fn iter(&self) -> impl Iterator<Item = &'a Email> {
        self.iter_all()
            .filter(|patch| diff(self.collection, patch).is_ok())
    }

    pub fn iter_all(&self) -> impl Iterator<Item = &'a Email> {
        self.series
            .patches
            .iter()
            .map(|&patch_index| &self.collection.emails[patch_index.as_usize()])
    }

    pub fn len_all(&self) -> usize {
        self.iter_all().count()
    }

    pub fn date(&self) -> i64 {
        self.series.date
    }

    pub fn get_version(&self) -> String {
        format!("v{}", self.series.version)
    }

    pub fn len(&self) -> usize {
        self.iter().count()
    }
}
