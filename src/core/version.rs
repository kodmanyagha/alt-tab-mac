// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

/// A release version such as `0.2.3` (a leading `v`, as in tags, is accepted).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseVersionError;

impl FromStr for Version {
    type Err = ParseVersionError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim().trim_start_matches('v');
        let parts: Vec<u32> =
            text.split('.').map(str::parse).collect::<Result<_, _>>().map_err(|_| ParseVersionError)?;
        let [major, minor, patch] = parts[..] else {
            return Err(ParseVersionError);
        };
        Ok(Self { major, minor, patch })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Version {
        text.parse().unwrap()
    }

    #[test]
    fn tags_and_plain_versions_parse_the_same() {
        assert_eq!(v("v0.2.3"), v("0.2.3"));
        assert_eq!(v("0.2.3").to_string(), "0.2.3");
    }

    #[test]
    fn versions_compare_numerically() {
        assert!(v("0.2.10") > v("0.2.9"), "10 is newer than 9, not older as text would say");
        assert!(v("1.0.0") > v("0.9.9"), "the major version decides first");
    }

    #[test]
    fn malformed_versions_are_rejected() {
        for text in ["", "0.2", "0.2.3.4", "0.2.x", "latest"] {
            assert_eq!(text.parse::<Version>(), Err(ParseVersionError), "{text:?} is not a version");
        }
    }
}
