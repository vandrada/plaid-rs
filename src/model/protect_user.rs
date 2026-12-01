use serde::{Serialize, Deserialize};
///Represents an end user for `/protect/compute` requests.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectUser {
    ///A unique ID representing the end user, previously passed to `/user/create`. Maximum of 128 characters. Typically this will be a user ID number from your application. Personally identifiable information, such as an email address or phone number, should not be used in the `client_user_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_user_id: Option<String>,
    ///The Plaid User ID returned from a previous call to `/user/create`. This or `client_user_id` can be provided, not both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}
impl std::fmt::Display for ProtectUser {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
