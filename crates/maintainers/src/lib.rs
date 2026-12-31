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

//! Processing of the `MAINTAINERS` file, typically found in the project's root
//! directory.
//!
//! For more information on how the data within this file is organized, refer to
//! [^1] and [^2].
//!
//! # Example
//!
//! ```rust
#![doc = include_str!("../examples/complete.rs")]
//! ```
//!
#![doc = include_str!("../README")]
//!
//! [^1]: <https://docs.kernel.org/process/maintainers.html>
//! [^2]: <https://www.kernel.org/doc/linux/MAINTAINERS>

mod model;
mod parser;
mod save;

pub use parser::maintainers_dir;
pub use parser::process_blobs;
pub use parser::process_path;

pub use model::{MaintainersTable, Role, TreeRef};
pub use parser::FilterListOptions;
pub use parser::try_read;
pub use save::{JsonSaver, MaintainersSaver, TableSaver};
