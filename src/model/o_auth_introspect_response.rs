use serde::{Serialize, Deserialize};
///OAuth token introspect response
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OAuthIntrospectResponse {
    ///Boolean indicator of whether or not the presented token is currently active. A `true` value indicates that the token has been issued, has not been revoked, and is within the time window of validity.
    pub active: bool,
    ///Audience of the token
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aud: Option<String>,
    ///Expiration time as UNIX timestamp since January 1 1970 UTC
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exp: Option<i64>,
    ///Issued at time as UNIX timestamp since January 1 1970 UTC
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iat: Option<i64>,
    ///Issuer of the token
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iss: Option<String>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    /**A space-separated list of scopes associated with this token, in the format described in [https://datatracker.ietf.org/doc/html/rfc6749#section-3.3](https://datatracker.ietf.org/doc/html/rfc6749#section-3.3). Currently accepted values are:

`user:read` allows reading user data.

`user:write` allows writing user data.

`exchange` allows exchanging a token using the `urn:plaid:params:oauth:user-token` subject token type.

`mcp:dashboard` allows access to the MCP dashboard server.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    ///Subject of the token
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub: Option<String>,
    ///Type of the token
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_type: Option<String>,
    ///User ID of the token
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}
impl std::fmt::Display for OAuthIntrospectResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
