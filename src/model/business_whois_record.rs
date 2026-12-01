use serde::{Serialize, Deserialize};
///WHOIS metadata for the business website domain.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessWhoisRecord {
    ///An ISO8601 formatted timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain_created_at: Option<chrono::DateTime<chrono::Utc>>,
    ///An ISO8601 formatted timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain_expires_at: Option<chrono::DateTime<chrono::Utc>>,
    ///An ISO8601 formatted timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain_updated_at: Option<chrono::DateTime<chrono::Utc>>,
    ///Domain registrar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registrar: Option<String>,
}
impl std::fmt::Display for BusinessWhoisRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
