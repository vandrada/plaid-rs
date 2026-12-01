use serde::{Serialize, Deserialize};
///Details about the end user. Required if a root-level `user_id` is not provided.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionTokenCreateRequestUser {
    ///A unique ID representing the end user. Typically this will be a user ID number from your application. Personally identifiable information, such as an email address or phone number, should not be used in the `client_user_id`. It is currently used as a means of searching logs for the given user in the Plaid Dashboard.
    pub client_user_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<serde_json::Value>,
}
impl std::fmt::Display for SessionTokenCreateRequestUser {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
