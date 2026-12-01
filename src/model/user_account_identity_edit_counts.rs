use serde::{Serialize, Deserialize};
///Edit counts over various time periods.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserAccountIdentityEditCounts {
    ///Number of edits in the last 1 day
    #[serde(rename = "edits_1d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edits1_d: Option<i64>,
    ///Number of edits in the last 30 days
    #[serde(rename = "edits_30d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edits30_d: Option<i64>,
    ///Number of edits in the last 365 days
    #[serde(rename = "edits_365d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edits365_d: Option<i64>,
    ///Total number of edits
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edits_all_time: Option<i64>,
    ///Number of edits in the current session
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edits_current: Option<i64>,
}
impl std::fmt::Display for UserAccountIdentityEditCounts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
