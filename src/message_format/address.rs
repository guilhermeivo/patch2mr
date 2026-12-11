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

pub type Uri = String;

/// RFC 5322: Internet Message
///
/// simplified example:
///
/// name-addr
///  |
///  +- [display-name] angle-addr
///       |             |
///       |             +- "<" addr-spec ">"
///       |                     |
///       |                     +- local-part "@" domain
///       +- phrase
#[derive(Debug, Default, PartialEq, Eq)]
pub struct AddrSpec {
    local_part: String,
    domain: String,
}

impl AddrSpec {
    pub fn new(addr_spec: &str) -> Self {
        let addr_spec = addr_spec.trim();

        let Some((local_part, domain)) = addr_spec.split_once('@') else {
            return Self::default();
        };
        AddrSpec {
            local_part: local_part.to_string(),
            domain: domain.to_string()
        }
    }
}

/// Represents a name-addr from RFC 5322.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct NameAddr {
    display_name: Option<String>,
    addr_spec: AddrSpec,
}

impl NameAddr {
    pub fn new(name_addr: &str) -> Self {
        let name_addr = name_addr.trim();

        let Some((display_name, addr_spec)) = name_addr
            .trim_matches('>')
            .split_once('<') else { return Self::default(); };
        let display_name = display_name.trim().trim_matches('"').to_string();
        let display_name = if !display_name.is_empty() {
            Some(display_name)
        } else {
            None
        };
        Self {
            display_name: display_name,
            addr_spec: AddrSpec::new(&addr_spec),
        }
    }

    fn local_part(&self) -> &str {
        &self.addr_spec.local_part
    }

    fn domain(&self) -> &str {
        &self.addr_spec.domain
    }
}
