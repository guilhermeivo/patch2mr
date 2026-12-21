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

use std::collections::HashMap;

#[derive(Debug, serde::Serialize)]
///```text
/// Patch Series
///  +- [PATCH {rfc} v{version} 1/3] ...
///  +- [PATCH {rfc} v{version} 2/3] ...
///  +- [PATCH {rfc} v{version} 3/3] ...
///```
pub struct PatchSeries {
    pub patches: Vec<usize>,
    pub version: u16,
    pub is_rfc: bool,
    pub date: i64,
}

impl PatchSeries {
    pub fn cover_letter<'a>(&self, patches: &'a [Email]) -> Option<&'a Email> {
        self.patch(0, patches)
    }

    pub fn patch<'a>(
        &self,
        position: usize,
        patches: &'a [Email],
    ) -> Option<&'a Email> {
        self.patches
            .get(position)
            .and_then(|&index| patches.get(index))
    }
}

#[derive(Debug, serde::Serialize)]
pub struct PatchSeriesIndex {
    pub series: Vec<PatchSeries>,
    pub series_of: Vec<Option<usize>>,
    pub series_by_thread: HashMap<String, Vec<usize>>,
}

pub fn index_patch_series(
    emails: &[Email]
) -> PatchSeriesIndex {
    let mut series_ix: HashMap<(&str, u16, &str), usize> = HashMap::new();

    let mut series: Vec<PatchSeries> = Vec::new();
    let mut series_of = vec![None; emails.len()];
    let mut series_by_thread: HashMap<String, Vec<usize>> = HashMap::new();

    for (i, email) in emails.iter().enumerate().filter(|(_, e)| e.types.contains(&EmailType::Patch)) {
        let key = email.series_key();
        let s = *series_ix.entry(key).or_insert_with(|| {
            series.push(PatchSeries {
                patches: vec![],
                version: email.version,
                is_rfc: false,
                date: email.date,
            });

            series_by_thread
                .entry(email.key.clone())
                .or_default()
                .push(series.len() - 1);

            series.len() - 1
        });

        series[s].patches.push(i);

        // if any patch is for an RFC, it makes the series an RFC
        series[s].is_rfc |= email.types.contains(&EmailType::Rfc);
        series[s].date = series[s].date.min(email.date);

        series_of[i] = Some(s);
    }

    for u in &mut series {
        u.patches.sort_by_key(|&p| {
            (emails[p].seq.map_or(1, |s| s.0), emails[p].date)
        });
    }

    PatchSeriesIndex { series, series_of, series_by_thread, }
}
