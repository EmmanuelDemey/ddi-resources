use std::fmt::{self};
use std::num::ParseIntError;
use std::str::FromStr;

use thiserror::Error;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Urn {
    agency: String,
    id: String,
    version: i32,
}

impl fmt::Display for Urn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "urn:ddi:{}:{}:{}", self.agency, self.id, self.version)
    }
}

impl Urn {
    pub fn new(agency: &str, id: &str, version: i32) -> Self {
        Self {
            agency: agency.to_string(),
            id: id.to_string(),
            version,
        }
    }
}

#[derive(Debug, PartialEq, Error)]
pub enum ParseUrnError {
    #[error("format d'URN invalide, attendu urn:ddi:<agency>:<id>:<version>")]
    InvalidFormat,
    #[error("version invalide")]
    InvalidVersion(ParseIntError),
}

impl FromStr for Urn {
    type Err = ParseUrnError;
    fn from_str(urn: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = urn.split(':').collect();
        match parts.as_slice() {
            ["urn", "ddi", agency, id, version] => {
                let version = version
                    .parse::<i32>()
                    .map_err(ParseUrnError::InvalidVersion)?;
                Ok(Urn::new(agency, id, version))
            }
            _ => Err(ParseUrnError::InvalidFormat),
        }
    }
}

#[test]
fn should_return_urn() {
    let urn = Urn {
        agency: "ddi.resources".to_string(),
        id: "1".to_string(),
        version: 1,
    };
    assert_eq!(urn.to_string(), "urn:ddi:ddi.resources:1:1");
}

#[test]
fn should_return_urn_struct() -> anyhow::Result<()> {
    let urn = Urn::from_str("urn:ddi:ddi.resources:1:1")?;

    assert_eq!(urn, Urn::new("ddi.resources", "1", 1));
    Ok(())
}

#[test]
fn should_throw_invalid_version_exception() {
    let urn = Urn::from_str("urn:ddi:ddi.resources:1:q");
    assert!(matches!(urn, Err(ParseUrnError::InvalidVersion(_))));
}

#[test]
fn should_throw_invalid_format_exception() {
    let urn = Urn::from_str("urn:ddi:ddi.resources:1");
    assert!(matches!(urn, Err(ParseUrnError::InvalidFormat)));
}

#[test]
fn should_display_invalid_format_message() {
    let error = Urn::from_str("urn:ddi:x").unwrap_err();
    assert_eq!(
        error.to_string(),
        "format d'URN invalide, attendu urn:ddi:<agency>:<id>:<version>"
    )
}
