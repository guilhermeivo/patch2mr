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
use super::patch::EmailIndex;

use std::collections::HashMap;

use git2::Oid;

#[derive(Debug, serde::Serialize)]
///```text
/// Patch Series
///  +- [PATCH {rfc} v{version} 1/3] ...
///  +- [PATCH {rfc} v{version} 2/3] ...
///  +- [PATCH {rfc} v{version} 3/3] ...
///```
pub struct PatchSeries {
    pub patches: Vec<EmailIndex>,
    pub version: u16,
    pub is_rfc: bool,
    pub date: i64,
    #[serde(with = "crate::common::oid_serde")]
    pub base_commit: Option<Oid>,
    #[serde(with = "crate::common::oid_serde")]
    pub head_commit: Option<Oid>,
}

impl PatchSeries {
    pub fn new(
        patches: Vec<EmailIndex>,
        version: u16,
        is_rfc: bool,
        date: i64,
        base_commit: Option<Oid>,
        head_commit: Option<Oid>,
    ) -> Self {
        Self {
            patches,
            version,
            is_rfc,
            date,
            base_commit,
            head_commit,
        }
    }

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
            .and_then(|&index| patches.get(index.as_usize()))
    }

    pub fn set_base_commit(&mut self, oid: Option<Oid>) {
        self.base_commit = oid;
    }

    pub fn set_head_commit(&mut self, oid: Option<Oid>) {
        self.head_commit = oid;
    }
}

#[derive(Debug, serde::Serialize)]
pub struct PatchSeriesIndex {
    pub series: Vec<PatchSeries>,
}

pub fn index_patch_series(emails: &[Email]) -> PatchSeriesIndex {
    let mut series_ix: HashMap<(&str, u16, String), usize> = HashMap::new();

    let mut series: Vec<PatchSeries> = Vec::new();

    for (i, email) in emails
        .iter()
        .enumerate()
        .filter(|(_, e)| e.types.contains(&EmailType::Patch))
    {
        let key = email.series_key();
        let s = *series_ix.entry(key).or_insert_with(|| {
            let serie = PatchSeries::new(
                vec![],
                email.version,
                false,
                email.date,
                None,
                None,
            );
            series.push(serie);

            series.len() - 1
        });

        series[s].patches.push(EmailIndex(i));

        // if any patch is for an RFC, it makes the series an RFC
        series[s].is_rfc |= email.types.contains(&EmailType::Rfc);
        series[s].date = series[s].date.min(email.date);
    }

    for u in &mut series {
        u.patches.sort_by_key(|&p| {
            (
                emails[p.as_usize()].seq.map_or(1, |s| s.0),
                emails[p.as_usize()].date,
            )
        });
    }

    PatchSeriesIndex { series }
}
