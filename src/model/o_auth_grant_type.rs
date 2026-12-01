use serde::{Serialize, Deserialize};
/**The type of OAuth grant being requested:

`client_credentials` allows exchanging a client id and client secret for a refresh and access token.

`refresh_token` allows refreshing an access token using a refresh token. When using this grant type, only the `refresh_token` field is required (along with the `client_id` and `client_secret`).

`urn:ietf:params:oauth:grant-type:token-exchange` allows exchanging a subject token for an OAuth token. When using this grant type, the `audience`, `subject_token` and `subject_token_type` fields are required.

These grants are defined in their respective RFCs. `refresh_token` and `client_credentials` are defined in RFC 6749 and `urn:ietf:params:oauth:grant-type:token-exchange` is defined in RFC 8693.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum OAuthGrantType {
    #[serde(rename = "refresh_token")]
    RefreshToken,
    #[serde(rename = "urn:ietf:params:oauth:grant-type:token-exchange")]
    UrnIetfParamsOauthGrantTypeTokenExchange,
    #[serde(rename = "client_credentials")]
    ClientCredentials,
}
