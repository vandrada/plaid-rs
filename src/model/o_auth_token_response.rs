use serde::{Serialize, Deserialize};
///OAuth token grant success response
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OAuthTokenResponse {
    ///Access token for OAuth
    pub access_token: String,
    ///Time remaining in seconds before expiration.
    pub expires_in: i64,
    ///Refresh token for OAuth
    pub refresh_token: String,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///The type of the returned token. `Bearer` for OAuth access tokens.
    pub token_type: String,
}
impl std::fmt::Display for OAuthTokenResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
