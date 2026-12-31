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

use std::fmt;

use serde::{Deserialize, Serialize};

/// Represents a `addr-spec` from RFC 5322.
///
/// simplified example:
///
///```text
/// name-addr
///  |
///  +- [display-name] angle-addr
///       |             |
///       |             +- "<" addr-spec ">"
///       |                     |
///       |                     +- local-part "@" domain
///       +- phrase
///```
#[derive(Serialize, Deserialize, Debug, Default, PartialEq, Eq, Clone)]
pub struct AddrSpec {
    pub local_part: String,
    pub domain: String,
}

impl AddrSpec {
    pub fn new(addr_spec: &str) -> Self {
        let addr_spec = addr_spec.trim();

        let Some((local_part, domain)) = addr_spec.split_once('@') else {
            return Self::default();
        };
        AddrSpec {
            local_part: local_part.to_string(),
            domain: domain.to_string(),
        }
    }
}

impl fmt::Display for AddrSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.local_part, self.domain)
    }
}

/// Represents a `name-addr` from RFC 5322.
#[derive(Serialize, Deserialize, Debug, Default, PartialEq, Eq)]
pub struct NameAddr {
    pub display_name: Option<String>,
    pub addr_spec: AddrSpec,
}

impl NameAddr {
    pub fn new(name_addr: &str) -> Self {
        let name_addr = name_addr.trim();

        let Some((display_name, addr_spec)) = name_addr
            .trim_matches('>')
            .split_once('<')
        else {
            return Self {
                display_name: None,
                addr_spec: AddrSpec::new(&name_addr),
            };
        };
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

impl fmt::Display for NameAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.display_name {
            Some(display_name) => {
                write!(f, "{} <{}>", display_name, self.addr_spec)
            }
            None => write!(f, "<{}>", self.addr_spec),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_parse_addr_spec() {
        let addr = AddrSpec::new("jdoe@machine.example");

        assert_eq!(addr.local_part, "jdoe");
        assert_eq!(addr.domain, "machine.example");
    }

    #[test]
    fn should_parse_name_addr() {
        let addr = NameAddr::new("John Doe <jdoe@machine.example>");

        assert_eq!(addr.display_name, Some("John Doe".to_string()));
        assert_eq!(addr.local_part(), "jdoe");
        assert_eq!(addr.domain(), "machine.example");
    }

    #[test]
    fn should_parse_name_addr_with_quotes() {
        let addr = NameAddr::new(
            "\"Joe Q. Public\" <john.q.public@example.com>"
        );

        assert_eq!(addr.display_name, Some("Joe Q. Public".to_string()));
        assert_eq!(addr.local_part(), "john.q.public");
        assert_eq!(addr.domain(), "example.com");
    }

    #[test]
    fn should_parse_name_addr_with_special_characters() {
        let addr = NameAddr::new("Who? <one@y.test>");

        assert_eq!(addr.display_name, Some("Who?".to_string()));
        assert_eq!(addr.local_part(), "one");
        assert_eq!(addr.domain(), "y.test");
    }

    #[test]
    fn should_parse_name_addr_without_angle_brackets() {
        let addr = NameAddr::new("jdoe@example.org");

        assert_eq!(addr.display_name, None);
        assert_eq!(addr.local_part(), "jdoe");
        assert_eq!(addr.domain(), "example.org");
    }

    #[test]
    fn should_parse_name_addr_without_display_name() {
        let addr = NameAddr::new("<jdoe@machine.example>");

        assert_eq!(addr.display_name, None);
        assert_eq!(addr.local_part(), "jdoe");
        assert_eq!(addr.domain(), "machine.example");
    }
}
