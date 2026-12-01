use serde::{Serialize, Deserialize};
use super::BetaIssuesV1Issue;
///BetaIssuesV1ListResponse defines the response schema for `/beta/issues/v1/list`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BetaIssuesV1ListResponse {
    ///Critical and high-severity issues that are active or were resolved in the past 14 days. An empty list indicates that no matching issues were found.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub issues: Vec<BetaIssuesV1Issue>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for BetaIssuesV1ListResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
