use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::oauth_revoke`].

On request success, this will return a [`OAuthRevokeResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OauthRevokeRequest {
    pub client_secret: Option<String>,
    pub token: String,
}
impl FluentRequest<'_, OauthRevokeRequest> {
    ///Set the value of the client_secret field.
    pub fn client_secret(mut self, client_secret: &str) -> Self {
        self.params.client_secret = Some(client_secret.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, OauthRevokeRequest> {
    type Output = httpclient::InMemoryResult<crate::model::OAuthRevokeResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/oauth/revoke";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.client_secret {
                r = r.json(serde_json::json!({ "client_secret" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "token" : self.params.token }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Revoke an OAuth token

`/oauth/revoke` revokes an access or refresh token, preventing any further use. If a refresh token is revoked, all access and refresh tokens derived from it are also revoked, including exchanged tokens.

Note: This endpoint supports `Content-Type: application/x-www-form-urlencoded` as well as JSON. The fields for the form are equivalent to the fields for JSON and conform to the OAuth 2.0 specification.

See endpoint docs at <https://plaid.com/docs/api/oauth/#oauthrevoke>.*/
    pub fn oauth_revoke(&self, token: &str) -> FluentRequest<'_, OauthRevokeRequest> {
        FluentRequest {
            client: self,
            params: OauthRevokeRequest {
                client_secret: None,
                token: token.to_owned(),
            },
        }
    }
}
