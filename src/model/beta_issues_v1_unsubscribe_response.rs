use serde::{Serialize, Deserialize};
///BetaIssuesV1UnsubscribeResponse defines the response schema for `/beta/issues/v1/unsubscribe`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BetaIssuesV1UnsubscribeResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for BetaIssuesV1UnsubscribeResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
