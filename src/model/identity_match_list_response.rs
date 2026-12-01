use serde::{Serialize, Deserialize};
use super::IdentityMatchListAttempt;
///IdentityMatchListResponse defines the response schema for `/identity/match/list`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IdentityMatchListResponse {
    ///Whether more attempts remain in the query window.
    pub has_more: bool,
    ///Page of Link-originated Identity Match attempts ordered by creation time, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub identity_match_attempts: Vec<IdentityMatchListAttempt>,
    ///Cursor for the next page. Null when there are no more pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for IdentityMatchListResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
