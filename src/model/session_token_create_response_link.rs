use serde::{Serialize, Deserialize};
///Response data for `/session/token/create` intended for use with the Link SDK.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionTokenCreateResponseLink {
    ///The expiration date for the `link_token`, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format. A `link_token` created to generate a `public_token` that will be exchanged for a new `access_token` expires after 4 hours. A `link_token` created for an existing Item (such as when updating an existing `access_token` by launching Link in update mode) expires after 30 minutes.
    pub expiration: chrono::DateTime<chrono::Utc>,
    ///A Link token, which can be supplied to Link in order to initialize it and receive a `public_token`.
    pub link_token: String,
    ///A unique user identifier, created by `/user/create`. Integrations that began using `/user/create` after December 10, 2025 use this field to identify a user instead of the `user_token`. For more details, see [New User APIs](https://plaid.com/docs/api/users/user-apis).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}
impl std::fmt::Display for SessionTokenCreateResponseLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
