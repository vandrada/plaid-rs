use serde::{Serialize, Deserialize};
///UserAccountSessionEventSendResponse defines the response schema for `/user_account/session/event/send`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserAccountSessionEventSendResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for UserAccountSessionEventSendResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
