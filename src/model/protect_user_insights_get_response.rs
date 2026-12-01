use serde::{Serialize, Deserialize};
use super::{LatestScoredEvent, ProtectReport};
///Response object for /protect/user/insights/get
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectUserInsightsGetResponse {
    ///The latest scored event for a user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_scored_event: Option<LatestScoredEvent>,
    ///List of Protect reports associated with this user, limited to the most recent 100 reports in reverse chronological order (newest first).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reports: Option<Vec<ProtectReport>>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///The Plaid User ID. If a `client_user_id` was provided in the request instead of a `user_id`, a new `user_id` will be generated if one doesn't already exist for that `client_user_id`.
    pub user_id: String,
}
impl std::fmt::Display for ProtectUserInsightsGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
