use serde::{Serialize, Deserialize};
use super::BetaIssuesV1Issue;
///BetaIssuesV1MatchResponse defines the response schema for `/beta/issues/v1/match`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BetaIssuesV1MatchResponse {
    ///Issues matched to the Item. An empty list indicates that no matching issues were found.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub issues: Vec<BetaIssuesV1Issue>,
    ///The identifier of the Item used to match issues.
    pub item_id: String,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for BetaIssuesV1MatchResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
