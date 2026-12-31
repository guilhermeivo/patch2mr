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

//! RFC 3986: Uniform Resource Identifier

use std::fmt;

use serde::{Deserialize, Serialize};

pub type UriString = String;

/// Represents a `uri` from RFC 5322.
///
/// ```text
///   foo://example.com:8042/over/there?name=ferret#nose
///   \_/   \______________/\_________/ \_________/ \__/
///    |           |            |            |        |
/// scheme     authority       path        query   fragment
/// ```
#[doc(alias = "Uniform Resource Identifier")]
#[derive(Serialize, Deserialize, Debug, Default, PartialEq, Eq, Clone)]
pub struct Uri {
    pub scheme: String,
    pub authority: String,
    pub path: String,
    pub query: String,
    pub fragment: String,
}

fn strip_after<'a>(value: &'a str, matches: &str) -> &'a str {
    let mut out = value;
    if let Some((start, _)) = value.split_once(matches) {
        out = start;
    };
    out
}

impl Uri {
    fn get_schema(value: &str) -> Option<String> {
        if let Some((schema, _)) = value.split_once(':') {
            return Some(schema.to_string());
        };
        None
    }

    fn get_authority(value: &str) -> Option<String> {
        let mut out = value;
        if let Some((_, authority)) = out.split_once(":") {
            out = authority.trim_start_matches("//");
        };
        out = strip_after(out, "/");
        out = strip_after(out, "?");
        out = strip_after(out, "#");
        Some(out.trim_matches('/').to_string())
    }

    fn get_path(value: &str) -> Option<String> {
        let mut comp = value;
        let mut out = "";
        if let Some((_, rest)) = comp.split_once(":") {
            comp = rest.trim_start_matches("//");
        };
        if let Some((_, path)) = comp.split_once("/") {
            out = path;
        };
        out = strip_after(out, "?");
        out = strip_after(out, "#");
        if out.is_empty() {
            None
        } else {
            Some(out.trim_start_matches('/').to_string())
        }
    }

    fn get_query(value: &str) -> Option<String> {
        let mut out = "";
        if let Some((_, query)) = value.split_once("?") {
            out = query;
        };
        out = strip_after(out, "#");
        if out.is_empty() {
            None
        } else {
            Some(out.to_string())
        }
    }

    fn get_fragment(value: &str) -> Option<String> {
        let mut out = "";
        if let Some((_, fragment)) = value.split_once("#") {
            out = fragment;
        };
        if out.is_empty() {
            None
        } else {
            Some(out.to_string())
        }
    }

    pub fn new(uri: &str) -> Self {
        let uri = uri.trim();
        let mut out = Self::default();

        if let Some(scheme) = Uri::get_schema(uri) {
            out.scheme = scheme;
        };
        if let Some(authority) = Uri::get_authority(uri) {
            out.authority = authority;
        };
        if let Some(path) = Uri::get_path(uri) {
            out.path = path;
        };
        if let Some(query) = Uri::get_query(uri) {
            out.query = query;
        };
        if let Some(fragment) = Uri::get_fragment(uri) {
            out.fragment = fragment;
        };

        out
    }
}

impl fmt::Display for Uri {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.scheme.is_empty() {
            write!(f, "{}://", self.scheme)?;
        }
        write!(f, "{}", self.authority)?;
        if !self.path.is_empty()
            || !self.query.is_empty()
            || !self.fragment.is_empty()
        {
            write!(f, "/")?;
        }
        write!(f, "{}", self.path)?;
        if !self.query.is_empty() {
            write!(f, "?{}", self.query)?;
        }
        if !self.fragment.is_empty() {
            write!(f, "#{}", self.fragment)?;
        }
        write!(f, "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_parse_uri_ftp() {
        let uri = Uri::new("ftp://ftp.is.co.za/rfc/rfc1808.txt");

        assert_eq!(uri.scheme, "ftp");
        assert_eq!(uri.authority, "ftp.is.co.za");
        assert_eq!(uri.path, "rfc/rfc1808.txt");
        assert_eq!(uri.query, "");
        assert_eq!(uri.fragment, "");
    }

    #[test]
    fn should_parse_uri_http() {
        let uri = Uri::new("http://www.ietf.org/rfc/rfc2396.txt");

        assert_eq!(uri.scheme, "http");
        assert_eq!(uri.authority, "www.ietf.org");
        assert_eq!(uri.path, "rfc/rfc2396.txt");
        assert_eq!(uri.query, "");
        assert_eq!(uri.fragment, "");
    }

    #[test]
    fn should_parse_uri_ldap() {
        let uri = Uri::new("ldap://[2001:db8::7]/c=GB?objectClass?one");

        assert_eq!(uri.scheme, "ldap");
        assert_eq!(uri.authority, "[2001:db8::7]");
        assert_eq!(uri.path, "c=GB");
        assert_eq!(uri.query, "objectClass?one");
        assert_eq!(uri.fragment, "");
    }

    #[test]
    fn should_parse_uri_mailto() {
        let uri = Uri::new("mailto:John.Doe@example.com");

        assert_eq!(uri.scheme, "mailto");
        assert_eq!(uri.authority, "John.Doe@example.com");
        assert_eq!(uri.path, "");
        assert_eq!(uri.query, "");
        assert_eq!(uri.fragment, "");
    }

    #[test]
    fn should_parse_uri_telnet() {
        let uri = Uri::new("telnet://192.0.2.16:80/");

        assert_eq!(uri.scheme, "telnet");
        assert_eq!(uri.authority, "192.0.2.16:80");
        assert_eq!(uri.path, "");
        assert_eq!(uri.query, "");
        assert_eq!(uri.fragment, "");
    }

    #[test]
    fn should_parse_uri_tel() {
        let uri = Uri::new("tel:+1-816-555-1212");

        assert_eq!(uri.scheme, "tel");
        assert_eq!(uri.authority, "+1-816-555-1212");
        assert_eq!(uri.path, "");
        assert_eq!(uri.query, "");
        assert_eq!(uri.fragment, "");
    }

    #[test]
    fn should_parse_uri_ssh() {
        let uri = Uri::new(
            "ssh://git@gitolite.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git#master",
        );

        assert_eq!(uri.scheme, "ssh");
        assert_eq!(uri.authority, "git@gitolite.kernel.org");
        assert_eq!(uri.path, "pub/scm/linux/kernel/git/torvalds/linux.git");
        assert_eq!(uri.query, "");
        assert_eq!(uri.fragment, "master");
    }
}
