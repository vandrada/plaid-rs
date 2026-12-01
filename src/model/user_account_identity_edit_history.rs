use serde::{Serialize, Deserialize};
use super::{UserAccountIdentityEditCounts, UserAccountIdentityOfficialDocument};
///Statistics tracking the number of edits made to identity fields over various time periods.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserAccountIdentityEditHistory {
    ///Edit counts over various time periods.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<UserAccountIdentityEditCounts>,
    ///Edit counts over various time periods.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<UserAccountIdentityEditCounts>,
    ///Edit counts over various time periods.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<UserAccountIdentityEditCounts>,
    ///Edit counts over various time periods.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<UserAccountIdentityEditCounts>,
    ///Official identity document edit statistics.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official_document: Option<UserAccountIdentityOfficialDocument>,
}
impl std::fmt::Display for UserAccountIdentityEditHistory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
