use serde::{Serialize, Deserialize};
///SandboxItemApplicationSeedResponse defines the response schema for `/sandbox/item/application/seed`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SandboxItemApplicationSeedResponse {
    ///The `item_id` of the newly seeded item representing the application connection.
    pub item_id: String,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for SandboxItemApplicationSeedResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
