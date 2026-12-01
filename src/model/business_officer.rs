use serde::{Serialize, Deserialize};
///An officer of the business.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessOfficer {
    ///The officer's full name. Must have at least one character and a maximum length of 500 characters.
    pub name: String,
}
impl std::fmt::Display for BusinessOfficer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
