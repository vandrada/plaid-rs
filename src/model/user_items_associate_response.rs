use serde::{Serialize, Deserialize};
///UserItemsAssociateResponse defines the response schema for `/user/items/associate`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserItemsAssociateResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for UserItemsAssociateResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
