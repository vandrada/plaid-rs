use serde::{Serialize, Deserialize};
use super::{FraudAttributes, TrustIndex};
///Response object for /protect/event/send
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectEventSendResponse {
    ///The id of the recorded event.
    pub event_id: String,
    ///Event fraud attributes as an arbitrary set of key-value pairs. The set of attributes returned varies by model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fraud_attributes: Option<FraudAttributes>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///Represents a calculated Trust Index Score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trust_index: Option<TrustIndex>,
}
impl std::fmt::Display for ProtectEventSendResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
