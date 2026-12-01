use serde::{Serialize, Deserialize};
use super::{FraudAttributes, TrustIndex};
///Response object for /protect/event/get
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectEventGetResponse {
    ///The event ID.
    pub event_id: String,
    ///The external event type, when one is available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_type: Option<String>,
    ///Event fraud attributes as an arbitrary set of key-value pairs. The set of attributes returned varies by model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fraud_attributes: Option<FraudAttributes>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///The timestamp of the event, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format, e.g. `"2017-09-14T14:42:19.350Z"`
    pub timestamp: chrono::DateTime<chrono::Utc>,
    ///Represents a calculated Trust Index Score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trust_index: Option<TrustIndex>,
}
impl std::fmt::Display for ProtectEventGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
