use std::fmt::{self};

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

#[test]
fn should_return_urn() {
    let urn = URN {
        agency: "ddi.resources".to_string(),
        id: "1".to_string(),
        version: 1,
    };
    assert_eq!(urn.to_string(), "urn:ddi:ddi.resources:1:1")
}
