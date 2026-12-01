use serde::{Serialize, Deserialize};
use super::SessionTokenCreateResponseLink;
///SessionTokenCreateResponse defines the response schema for `/session/token/create`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionTokenCreateResponse {
    ///Response data for `/session/token/create` intended for use with the Link SDK.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<SessionTokenCreateResponseLink>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for SessionTokenCreateResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
