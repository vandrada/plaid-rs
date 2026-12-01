use serde::{Serialize, Deserialize};
use super::ProtectIncidentAmount;
///Details about the incident event.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectIncidentEvent {
    ///An access token associated with the Item related to this incident.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_token: Option<String>,
    ///The monetary amount associated with the incident.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<ProtectIncidentAmount>,
    ///A unique identifier for an Identity Verification session that may be associated with this incident.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idv_session_id: Option<String>,
    ///A unique ID representing the incident in your system. Personally identifiable information, such as an email address or phone number, should not be used in this field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub internal_reference: Option<String>,
    ///An `item_id` associated with the Item related to this incident. To identify an Item when creating a report, provide `access_token`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    ///A unique identifier for a Link session that may be associated with this incident.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_session_id: Option<String>,
    ///A globally unique identifier representing a Protect event that may be associated with this incident.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protect_event_id: Option<String>,
    ///The unique ID used to refer to a Signal transaction evaluation that may be associated with this incident.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal_client_transaction_id: Option<String>,
    ///The timestamp when the incident occurred, in ISO 8601 format (e.g., '2020-07-24T03:26:02Z').
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<chrono::DateTime<chrono::Utc>>,
}
impl std::fmt::Display for ProtectIncidentEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
