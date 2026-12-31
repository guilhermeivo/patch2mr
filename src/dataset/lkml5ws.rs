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

//! Schema definition of the Columnar dataset:
//!
//! | Column                   | Description                                   |
//! |--------------------------|-----------------------------------------------|
//! | message_id               | Email Message-ID header                       |
//! | from                     | Sender email address                          |
//! | from_canonical_addr      | Canonical from address resolved via mailmap   |
//! | to                       | Recipients (To field)                         |
//! | cc                       | CC recipients                                 |
//! | subject                  | Email subject line                            |
//! | has_patch_subject_tag    | Presence "patch tag" in the subject           |
//! | has_rfc_subject_tag      | Presence "RFC tag" in the subject             |
//! | has_response_subject_tag | Presence of "Re/Res tag" in the subject       |
//! | has_forward_subject_tag  | Presence of "Fwd/Fd tag" in the subject       |
//! | patch_version            | Version of patch                              |
//! | patchset_sequence_number | Sequence string                               |
//! | subject_tags             | All tags extracted from the subject           |
//! | untagged_subject         | The subject removed from all tags             |
//! | date                     | Dataset email date                            |
//! | client-date              | Raw date from email client                    |
//! | in_reply_to              | In-Reply-To header                            |
//! | references               | References headers                            |
//! | x-mailing-list           | Mailing list name                             |
//! | trailers                 | Signature block attribution and identification|
//! | trailers_canonical_addr  | Canonical trailer addresses resolved          |
//! | code                     | Code snippets extracted from email            |
//! | raw_body                 | Complete raw email body                       |
//! | body_sha1                | Sha1 hashsum of the raw body                  |
//! | fixes_body_tags          | List of "Fixes" tags found in the body        |
//! | _source_reference        | Provenance tracking: source back reference    |
//!
//! Link: <https://doi.org/10.5281/zenodo.17567225>

use super::common::{RecordParquet, col};
use crate::BoxError;
use crate::contribution::email::{Email, process_meta};

use std::collections::HashMap;
use std::fs;
use std::fs::File;
use std::path::{Path, PathBuf};

use arrow_array::{Array, ListArray, StringArray, StructArray};
use parquet::arrow::ProjectionMask;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::arrow::arrow_reader::RowSelection;

use rayon::prelude::*;

// TODO: In more recent versions of lkml5ws, it is possible to capture the
// NameAddr based on .mailmap
const NAMES_COLUMNS: &[&str] = &[
    // Email sender
    "from",

    // Infered Mail Timestamp
    "date",

    // Unique identifier for this email message
    "message_id",

    // Message ID of the email replied to, if existent
    "in_reply_to",

    // Message IDs of other emails referenced by the email
    "references",

    // Each signature is parsed to a dictionary with the attribution and
    // the contributor ("identification")
    "trailers",

    "has_patch_tag",
    "has_rfc_tag",
    "has_response_tag",
    "has_forward_tag",
    "patch_version",
    "patchset_sequence_number",
    "untagged_subject",

    "body_sha1",
];

pub fn glob_format_lists(parent: &Path, list: &String) -> PathBuf {
    let path_str = format!(
        "{}list={}/list_data.parquet",
        parent.display(),
        list
    );
    PathBuf::from(&path_str)
}

pub fn read_bodies(
    paths: &[PathBuf],
    mut need: Vec<(u32, u32)>,
) -> Result<HashMap<(u32, u32), String>, BoxError> {
    need.sort_unstable();
    need.dedup();
    let groups: Vec<(u32, Vec<u32>)> = need
        .chunk_by(|a, b| a.0 == b.0)
        .map(|g| (g[0].0, g.iter().map(|x| x.1).collect()))
        .collect();

    let parts = groups
        .par_iter()
        .map(|(f, rows)| -> Result<Vec<((u32, u32), String)>, BoxError> {
            let builder = ParquetRecordBatchReaderBuilder::try_new(
                fs::File::open(&paths[*f as usize])?,
            )?;
            let total = builder.metadata().file_metadata().num_rows() as usize;
            let c = builder.schema().index_of("raw_body")?;
            let mask = ProjectionMask::roots(builder.parquet_schema(), [c]);

            let mut ranges = Vec::new();
            let (mut start, mut prev) = (rows[0] as usize, rows[0] as usize);
            for &r in &rows[1..] {
                let r = r as usize;
                if r != prev + 1 {
                    ranges.push(start..prev + 1);
                    start = r;
                }
                prev = r;
            }
            ranges.push(start..prev + 1);
            let sel = RowSelection::from_consecutive_ranges(
                ranges.into_iter(),
                total,
            );

            let reader = builder
                .with_projection(mask)
                .with_row_selection(sel)
                .with_batch_size(1024)
                .build()?;
            let mut out = Vec::with_capacity(rows.len());
            let mut it = rows.iter();
            for batch in reader {
                let batch = batch?;
                let array = batch
                    .column(0)
                    .as_any()
                    .downcast_ref::<StringArray>()
                    .ok_or("raw_body type")?;
                for i in 0..array.len() {
                    let r = *it.next().ok_or("row mismatch")?;
                    out.push((
                        (*f, r),
                        if array.is_null(i) {
                            String::new()
                        } else {
                            array.value(i).to_owned()
                        },
                    ));
                }
            }
            Ok(out)
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(parts.into_iter().flatten().collect())
}

pub fn load_dataset(path: &Path, file_id: u32) -> Result<Vec<Email>, BoxError> {
    if !path.exists() {
        return Ok(Vec::new());
    }

    let file = File::open(path)?;
    let builder = ParquetRecordBatchReaderBuilder::try_new(file)?;

    let index = NAMES_COLUMNS
        .iter()
        .map(|n| builder.schema().index_of(n))
        .collect::<Result<Vec<_>, _>>()?;
    let mask = ProjectionMask::roots(builder.parquet_schema(), index);
    let mut reader = builder
        .with_projection(mask)
        .with_batch_size(32768)
        .build()?;

    let mut out: Vec<Email> = Vec::new();
    let mut row_offset = 0u32;

    while let Some(batch) = reader.next().transpose()? {
        let references: &ListArray = col(&batch, "references")?;
        let references_v = references
            .values()
            .as_any()
            .downcast_ref::<StringArray>()
            .ok_or("references")?;

        let trailers: &ListArray = col(&batch, "trailers")?;
        let trailers_v = trailers
            .values()
            .as_any()
            .downcast_ref::<StructArray>()
            .ok_or("trailers")?;

        let trailers_attr = trailers_v
            .column_by_name("attribution")
            .and_then(|c| c.as_any().downcast_ref::<StringArray>())
            .ok_or("attribution")?;

        let trailers_id = trailers_v
            .column_by_name("identification")
            .and_then(|c| c.as_any().downcast_ref::<StringArray>())
            .ok_or("identification")?;

        let record = RecordParquet {
            message_id: col(&batch, "message_id")?,
            from: col(&batch, "from")?,
            has_patch_tag: col(&batch, "has_patch_tag")?,
            has_rfc_tag: col(&batch, "has_rfc_tag")?,
            has_response_tag: col(&batch, "has_response_tag")?,
            has_forward_tag: col(&batch, "has_forward_tag")?,
            patch_version: col(&batch, "patch_version")?,
            patchset_sequence_number: col(&batch, "patchset_sequence_number")?,
            title: col(&batch, "untagged_subject")?,
            date: col(&batch, "date")?,
            in_reply_to: col(&batch, "in_reply_to")?,
            sha: col(&batch, "body_sha1")?,
            references,
            references_v,
            trailers,
            trailers_attr,
            trailers_id,
        };

        for i in 0..batch.num_rows() {
            out.push(process_meta(file_id, row_offset, &record, i)?.unwrap());
        }

        row_offset += batch.num_rows() as u32;
    }
    Ok(out)
}
