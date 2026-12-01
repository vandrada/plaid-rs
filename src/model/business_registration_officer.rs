use serde::{Serialize, Deserialize};
///An officer listed on a registration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessRegistrationOfficer {
    ///The officer's name. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    ///The officer's titles on the registration.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub titles: Vec<String>,
}
impl std::fmt::Display for BusinessRegistrationOfficer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
