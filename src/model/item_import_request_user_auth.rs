use serde::{Serialize, Deserialize};
///Object of user ID and auth token pair, permitting Plaid to aggregate a user's accounts
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ItemImportRequestUserAuth {
    ///Authorization token used by the legacy Plaid Exchange integration; not required for Permissions Manager callers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth_token: Option<String>,
    ///Your persistent, unique identifier for the customer.
    pub user_id: String,
}
impl std::fmt::Display for ItemImportRequestUserAuth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
