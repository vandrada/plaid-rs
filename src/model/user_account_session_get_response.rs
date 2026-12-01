use serde::{Serialize, Deserialize};
use super::{
    IdentityVerificationStatus, UserAccountIdentity, UserAccountIdentityEditHistory,
    UserAccountItem,
};
///UserAccountSessionGetResponse defines the response schema for `/user_account/session/get`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAccountSessionGetResponse {
    ///The identity data permissioned by the end user during the authorization flow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<UserAccountIdentity>,
    ///Statistics tracking the number of edits made to identity fields over various time periods.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_edit_history: Option<UserAccountIdentityEditHistory>,
    ///Overall IDV status for the session. Omitted when IDV status retrieval is disabled, no verification exists, or its status is unavailable. Use the IDV endpoints for detailed results.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idv_session_status: Option<IdentityVerificationStatus>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<UserAccountItem>,
    ///The Link session identifier associated with this session. Null for sessions without a valid Link session identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_session_id: Option<String>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for UserAccountSessionGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
