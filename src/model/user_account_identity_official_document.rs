use serde::{Serialize, Deserialize};
use super::UserAccountIdentityEditCounts;
///Official identity document edit statistics.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserAccountIdentityOfficialDocument {
    ///Edit counts over various time periods.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ssn: Option<UserAccountIdentityEditCounts>,
}
impl std::fmt::Display for UserAccountIdentityOfficialDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
