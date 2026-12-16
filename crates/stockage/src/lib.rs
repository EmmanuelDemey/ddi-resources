use std::fmt::{self};
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct URN {
    agency: String,
    id: String,
    version: i32,
}

impl fmt::Display for URN {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "urn:ddi:{}:{}:{}", self.agency, self.id, self.version)
    }
}

impl URN {
    pub fn new(agency: &str, id: &str, version: i32) -> Self {
        Self {
            agency: agency.to_string(),
            id: id.to_string(),
            version,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum ParseUrnError {
    InvalidFormat,
    InvalidVersion(ParseIntError),
}

impl FromStr for URN {
    type Err = ParseUrnError;
    fn from_str(urn: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = urn.split(':').collect();
        match parts.as_slice() {
            ["urn", "ddi", agency, id, version] => {
                let version = version
                    .parse::<i32>()
                    .map_err(ParseUrnError::InvalidVersion)?;
                Ok(URN::new(agency, id, version))
            }
            _ => Err(ParseUrnError::InvalidFormat),
        }
    }
}

#[test]
fn should_return_urn() {
    let urn = URN {
        agency: "ddi.resources".to_string(),
        id: "1".to_string(),
        version: 1,
    };
    assert_eq!(urn.to_string(), "urn:ddi:ddi.resources:1:1")
}

#[test]
fn should_return_urn_struct() {
    let urn = URN::from_str("urn:ddi:ddi.resources:1:1").unwrap();

    assert_eq!(urn, URN::new("ddi.resources", "1", 1));
}

#[test]
fn should_throw_invalid_version_exception() {
    let urn = URN::from_str("urn:ddi:ddi.resources:1:q");
    assert!(matches!(urn, Err(ParseUrnError::InvalidVersion(_))));
}

#[test]
fn should_throw_invalid_format_exception() {
    let urn = URN::from_str("urn:ddi:ddi.resources:1");
    assert!(matches!(urn, Err(ParseUrnError::InvalidFormat)));
}
