use serde::{Serialize, Deserialize};
use super::ClientUserIdentity;
///UserGetResponse defines the response schema for `/user/get`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserGetResponse {
    ///Client provided user ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_user_id: Option<String>,
    ///Timestamp of user creation.
    pub created_at: chrono::DateTime<chrono::Utc>,
    ///The identity fields associated with a user. For a user to be eligible for a Plaid Check Consumer Report, all fields are required except `id_numbers`. Providing a partial SSN is strongly recommended, and improves the accuracy of matching user records during compliance processes such as file disclosure, dispute, or security freeze requests. If creating a report that will be shared with GSEs such as Fannie or Freddie, a full Social Security Number must be provided via the `id_numbers` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<ClientUserIdentity>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///Timestamp of last user update.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
    ///A unique user identifier, created by `/user/create`. Integrations that began using `/user/create` after December 10, 2025 use this field to identify a user instead of the `user_token`. For more details, see [New User APIs](https://plaid.com/docs/api/users/user-apis).
    pub user_id: String,
}
impl std::fmt::Display for UserGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
