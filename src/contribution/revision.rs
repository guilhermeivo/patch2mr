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

pub type RevisionIndex = Vec<usize>;

pub fn index_revisions(
    patches: &[Email],
    patch_series: &PatchSeriesIndex
) -> Vec<RevisionIndex> {
    let series = &patch_series.series;

    let mut revisions_ix: HashMap<(String, String), usize> = HashMap::new();
    let mut revisions: Vec<RevisionIndex> = Vec::new();

    for (series_index, series) in series.iter().enumerate() {
        let patch_cover_letter = series.cover_letter(&patches).unwrap();
        let key = patch_cover_letter.revision_key();
        let revisions_id = *revisions_ix.entry(key).or_insert_with(|| {
            revisions.push(RevisionIndex::default());
            revisions.len() - 1
        });

        revisions[revisions_id].push(series_index);
    }
    for c in &mut revisions {
        c.sort_by_key(|&u| (series[u].version, series[u].date));
    }

    revisions.sort_by_key(|c| series[c[0]].date);
    revisions
}
