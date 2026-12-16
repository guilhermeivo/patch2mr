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

use arrow_array::types::GenericStringType;
use arrow_array::{
    Array,
    BooleanArray,
    ListArray,
    StringArray,
    TimestampMicrosecondArray,
    UInt16Array,
    GenericByteArray,
};

pub struct GenericByteObjectData<K, V> {
    pub attr: K,
    pub id: V,
}

pub trait Record {
    fn message_id(&self, index: usize) -> Option<&str>;
    fn from(&self, index: usize) -> Option<&str>;
    fn has_patch_tag(&self, index: usize) -> bool;
    fn has_rfc_tag(&self, index: usize) -> bool;
    fn has_response_tag(&self, index: usize) -> bool;
    fn has_forward_tag(&self, index: usize) -> bool;
    fn patch_version(&self, index: usize) -> u16;
    fn patchset_sequence_number(&self, index: usize) -> Option<(u16, u16)>;
    fn title(&self, index: usize) -> Option<&str>;
    fn date(&self, index: usize) -> i64;
    fn in_reply_to(&self, index: usize) -> Option<&str>;
    fn sha(&self, index: usize) -> Option<&str>;
    
    fn references_iter(&self, index: usize) -> impl Iterator<Item = &str>;

    fn trailers_iter(
        &self,
        index: usize
    ) -> impl Iterator<Item = GenericByteObjectData<&str, &str>>;
}

pub struct RecordParquet<'a> {
    pub(crate) message_id: &'a StringArray,
    pub(crate) from: &'a StringArray,
    pub(crate) has_patch_tag: &'a BooleanArray,
    pub(crate) has_rfc_tag: &'a BooleanArray,
    pub(crate) has_response_tag: &'a BooleanArray,
    pub(crate) has_forward_tag: &'a BooleanArray,
    pub(crate) patch_version: &'a UInt16Array,
    pub(crate) patchset_sequence_number: &'a StringArray,
    pub(crate) title: &'a StringArray,
    pub(crate) date: &'a TimestampMicrosecondArray,
    pub(crate) in_reply_to: &'a StringArray,
    pub(crate) sha: &'a StringArray,
    pub(crate) references: &'a ListArray,
    pub(crate) references_v: &'a GenericByteArray<GenericStringType<i32>>,
    pub(crate) trailers: &'a ListArray,
    pub(crate) trailers_attr: &'a GenericByteArray<GenericStringType<i32>>,
    pub(crate) trailers_id: &'a GenericByteArray<GenericStringType<i32>>,
}

impl<'a> Record for RecordParquet<'a> {
    fn message_id(&self, index: usize) -> Option<&str> {
        let array = self.message_id;
        array.is_valid(index).then(|| array.value(index))
    }

    fn from(&self, index: usize) -> Option<&str> {
        let array = self.from;
        array.is_valid(index).then(|| array.value(index))
    }

    fn has_patch_tag(&self, index: usize) -> bool {
        flag(self.has_patch_tag, index)
    }

    fn has_rfc_tag(&self, index: usize) -> bool {
        flag(self.has_rfc_tag, index)
    }

    fn has_response_tag(&self, index: usize) -> bool {
        flag(self.has_response_tag, index)
    }

    fn has_forward_tag(&self, index: usize) -> bool {
        flag(self.has_forward_tag, index)
    }

    fn patch_version(&self, index: usize) -> u16 {
        let array = self.patch_version;
        if array.is_valid(index) {
            array.value(index).max(1)
        } else {
            1
        }
    }

    fn patchset_sequence_number(&self, index: usize) -> Option<(u16, u16)> {
        let parse_seq = |s: &str| {
            let (a, b) = s.trim().split_once('/')?;
            Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
        };

        let array = self.patchset_sequence_number;
        array
            .is_valid(index)
            .then(|| array.value(index))
            .and_then(parse_seq)
    }

    fn title(&self, index: usize) -> Option<&str> {
        let array = self.title;
        array.is_valid(index).then(|| array.value(index))
    }

    fn date(&self, index: usize) -> i64 {
        let array = self.date;
        if array.is_valid(index) { array.value(index) } else { 0 }
    }

    fn in_reply_to(&self, index: usize) -> Option<&str> {
        let array = self.in_reply_to;
        array.is_valid(index).then(|| array.value(index))
    }

    fn sha(&self, index: usize) -> Option<&str> {
        let array = self.sha;
        array.is_valid(index).then(|| array.value(index))
    }

    fn references_iter(
        &self,
        index: usize
    ) -> impl Iterator<Item = &str> {
        let (start, end) = if self.references.is_valid(index) {
            let offsets = self.references.value_offsets();

            (offsets[index] as usize, offsets[index + 1] as usize)
        } else {
            (0, 0)
        };

        (start..end).filter_map(move |i| {
            (self.references_v.is_valid(i))
                .then(|| self.references_v.value(i)
            )
        })
    }

    fn trailers_iter(
        &self,
        index: usize
    ) -> impl Iterator<Item = GenericByteObjectData<&str, &str>> {
        let (start, end) = if self.trailers.is_valid(index) {
            let offsets = self.trailers.value_offsets();

            (offsets[index] as usize, offsets[index + 1] as usize)
        } else {
            (0, 0)
        };

        (start..end).filter_map(move |i| {
            (self.trailers_attr.is_valid(i) && self.trailers_id.is_valid(i))
                .then(|| GenericByteObjectData {
                    attr: self.trailers_attr.value(i),
                    id: self.trailers_id.value(i),
                })
        })
    }
}

#[inline]
pub fn col<'a, T: 'static>(
    b: &'a arrow_array::RecordBatch,
    n: &str
) -> Result<&'a T, String> {
    b.column_by_name(n)
        .ok_or_else(|| format!("{n} missing"))?
        .as_any()
        .downcast_ref::<T>()
        .ok_or_else(|| format!("{n}: invalid type"))
}

#[inline]
fn flag(a: &BooleanArray, i: usize) -> bool {
    a.is_valid(i) && a.value(i)
}
