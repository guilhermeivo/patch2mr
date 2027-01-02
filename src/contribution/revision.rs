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

use super::email::Email;
use super::patch_series::PatchSeriesIndex;

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SeriesIndex(pub usize);

impl SeriesIndex {
    pub fn as_usize(&self) -> usize {
        self.0
    }
}

#[derive(Debug, Default)]
pub struct Revision {
    pub indices: Vec<SeriesIndex>,
}

impl Revision {
    pub fn get(&self, index: usize) -> Option<&SeriesIndex> {
        self.indices.get(index)
    }

    pub fn first(&self) -> Option<&SeriesIndex> {
        self.indices.first()
    }

    pub fn last(&self) -> Option<&SeriesIndex> {
        self.indices.last()
    }

    pub fn iter(&self) -> impl Iterator<Item = &SeriesIndex> {
        self.indices.iter()
    }

    pub fn push(&mut self, value: SeriesIndex) {
        self.indices.push(value);
    }
}

#[derive(Debug)]
pub struct Revisions(pub Vec<Revision>);

impl Revisions {
    pub fn new(patches: &[Email], patch_series: &PatchSeriesIndex) -> Self {
        let series = &patch_series.series;

        let mut revisions_ix: HashMap<(String, String), usize> = HashMap::new();
        let mut revisions = Vec::new();

        for (series_index, series) in series.iter().enumerate() {
            let patch_cover_letter = series.cover_letter(&patches).unwrap();
            let key = patch_cover_letter.revision_key();
            let revisions_id = *revisions_ix.entry(key).or_insert_with(|| {
                revisions.push(Revision::default());
                revisions.len() - 1
            });

            revisions[revisions_id].push(SeriesIndex(series_index));
        }
        for revision in &mut revisions {
            revision.indices.sort_by_key(|&u| {
                (series[u.as_usize()].version, series[u.as_usize()].date)
            });
        }

        revisions.sort_by_key(|revision| {
            series[revision.indices[0].as_usize()].date
        });

        Self(revisions)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Revision> {
        self.0.iter()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn chunks(&self, size: usize) -> impl Iterator<Item = &[Revision]> {
        self.0.chunks(size)
    }
}
