use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::oauth_introspect`].

On request success, this will return a [`OAuthIntrospectResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OauthIntrospectRequest {
    pub client_secret: Option<String>,
    pub token: String,
}
impl FluentRequest<'_, OauthIntrospectRequest> {
    ///Set the value of the client_secret field.
    pub fn client_secret(mut self, client_secret: &str) -> Self {
        self.params.client_secret = Some(client_secret.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, OauthIntrospectRequest> {
    type Output = httpclient::InMemoryResult<crate::model::OAuthIntrospectResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/oauth/introspect";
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
    /**Get metadata about an OAuth token

`/oauth/introspect` returns metadata about an access token or refresh token.

Note: This endpoint supports `Content-Type: application/x-www-form-urlencoded` as well as JSON. The fields for the form are equivalent to the fields for JSON and conform to the OAuth 2.0 specification.

See endpoint docs at <https://plaid.com/docs/api/oauth/#oauthintrospect>.*/
    pub fn oauth_introspect(
        &self,
        token: &str,
    ) -> FluentRequest<'_, OauthIntrospectRequest> {
        FluentRequest {
            client: self,
            params: OauthIntrospectRequest {
                client_secret: None,
                token: token.to_owned(),
            },
        }
    }
}
