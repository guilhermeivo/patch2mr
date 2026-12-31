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

use rfc::message_format::address::NameAddr;

use crate::dataset::common::Record;

use std::fmt::Write;

#[derive(Debug, serde::Serialize, PartialEq)]
pub enum EmailType {
    Patch,
    Rfc,
    Reply,
}

#[derive(Debug, serde::Serialize)]
pub struct Email {
    pub file: u32,
    pub row: u32,

    pub id: String,
    pub parent: Option<String>,
    pub key: String,

    pub from: NameAddr,
    pub date: i64,
    pub types: Vec<EmailType>,
    pub version: u16,

    /// [ PATCH vX {initial_patchset: u16}/{final_patchset: u16} ]
    pub seq: Option<(u16, u16)>,

    pub title: String,
    pub sha1: String,

    // Reviewed-by / Acked-by / Tested-by
    pub approvals: Vec<NameAddr>,
}

impl Email {
    pub fn norm_title(&self) -> String {
        self.title
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    }

    pub fn prefix(&self) -> String {
        let mut prefix_ = String::new();
        if self.types.contains(&EmailType::Patch) {
            if self.version > 1 {
                write!(prefix_, "[PATCH v{}", self.version).unwrap();
            } else {
                write!(prefix_, "[PATCH").unwrap();
            }

            let seq = self.seq.unwrap_or((0, 0));
            if seq.1 > 0 {
                let width = seq.1.to_string().len();
                write!(prefix_, " {:0width$}/{:0width$}", seq.0, seq.1)
                    .unwrap();
            };
        }
        if self.types.contains(&EmailType::Patch) {
            write!(prefix_, "]").unwrap();
        }
        prefix_
    }

    pub fn revision_key(&self) -> (String, String) {
        (
            self.from.addr_spec.to_string(),
            self.norm_title().to_string(),
        )
    }

    pub fn series_key(&self) -> (&str, u16, String) {
        (self.key.as_str(), self.version, self.from.to_string())
    }
}

pub fn process_meta(
    file_id: u32,
    row_offset: u32,
    record: &impl Record,
    index: usize,
) -> Result<Option<Email>, Box<dyn std::error::Error + Send + Sync>> {
    let Some(id) = record.message_id(index) else {
        return Ok(None);
    };

    let mut iter = record.references_iter(index);

    let first_ref = iter.next(); // root
    let last_ref = iter.last(); // parent (fallback)

    let in_reply = record.in_reply_to(index).filter(|s| !s.is_empty());

    let parent = in_reply.or(last_ref);
    let key = first_ref.or(in_reply).unwrap_or(&id);

    let is_patch = record.has_patch_tag(index)
        && !record.has_response_tag(index)
        && !record.has_forward_tag(index);

    let mut approvals = Vec::new();
    for trailer in record.trailers_iter(index) {
        let a = trailer.attr.trim_end_matches(':').to_ascii_lowercase();

        if matches!(a.as_str(), "reviewed-by" | "acked-by" | "tested-by") {
            approvals.push(NameAddr::new(trailer.id));
        }
    }

    let mut types = vec![];
    if is_patch {
        types.push(EmailType::Patch);
    }
    if record.has_rfc_tag(index) {
        types.push(EmailType::Rfc);
    }
    if record.has_response_tag(index) {
        types.push(EmailType::Reply);
    }

    let from = record.from(index).map(str::to_owned).unwrap_or_default();

    Ok(Some(Email {
        file: file_id,
        row: row_offset + index as u32,

        id: id.to_owned(),
        parent: parent.map(str::to_owned),
        key: key.to_owned(),

        from: NameAddr::new(&from),
        date: record.date(index),
        types,
        version: record.patch_version(index),
        seq: record.patchset_sequence_number(index),
        title: if is_patch {
            record.title(index).unwrap().to_owned()
        } else {
            String::new()
        },
        sha1: if is_patch {
            record.sha(index).unwrap().to_owned()
        } else {
            String::new()
        },

        approvals,
    }))
}
