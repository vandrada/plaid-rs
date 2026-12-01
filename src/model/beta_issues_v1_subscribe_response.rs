use serde::{Serialize, Deserialize};
///BetaIssuesV1SubscribeResponse defines the response schema for `/beta/issues/v1/subscribe`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BetaIssuesV1SubscribeResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for BetaIssuesV1SubscribeResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
