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

//! **Note:** This library does not aim to provide complete implementations or
//! full compliance with the referenced specifications.
//!
//! # Supported specifications
//!
//! - [RFC 5322] — Internet Message Format (partial implementation). [^rfc5322]
//! - [RFC 3986] — Uniform Resource Identifier (URI): Generic Syntax (partial
//! implementation). [^rfc3986]
//!
//! # Examples
//!
//! ## Parsing an email address
//!
//! [`NameAddr`] represents a named mailbox address based on RFC 5322.
//!
//! ```rust
//! # use rfc::message_format::address::NameAddr;
//! #
//! # fn main() {
//! let addr = NameAddr::new("John Doe <jdoe@machine.example>");
//!
//! println!("{}", addr);
//! println!("{:#?}", addr);
//! # }
//! ```
//!
//! ## Parsing a URI
//!
//! [`Uri`] represents a Uniform Resource Identifier based on RFC 3986.
//!
//! ```rust
//! # use rfc::uri::Uri;
//! #
//! # fn main() {
//! let uri = Uri::new(
//!     "ssh://git@gitolite.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git#master"
//! );
//!
//! println!("{}", uri);
//! println!("{:#?}", uri);
//! # }
//! ```
//!
//! [^rfc5322]: <https://www.rfc-editor.org/info/rfc5322/>
//! [^rfc3986]: <https://www.rfc-editor.org/info/rfc3986/>
//! [^gitprotocol]: <https://git-scm.com/docs/gitprotocol-pack>
//!
//! [`NameAddr`]: message_format::address::NameAddr
//! [`Uri`]: uri::Uri

pub mod message_format;
pub mod uri;


#[doc(inline)]
pub use uri::Uri;

#[doc(inline)]
pub use message_format::address::{AddrSpec, NameAddr};
