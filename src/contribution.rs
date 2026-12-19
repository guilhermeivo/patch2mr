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

pub mod email;
pub mod patch;
pub mod patch_series;
pub mod revision;
