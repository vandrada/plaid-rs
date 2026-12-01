use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{OAuthGrantType, OAuthSubjectTokenType};
/**You should use this struct via [`PlaidClient::oauth_token`].

On request success, this will return a [`OAuthTokenResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OauthTokenRequest {
    pub audience: Option<String>,
    pub client_secret: Option<String>,
    pub grant_type: OAuthGrantType,
    pub refresh_token: Option<String>,
    pub resource: Option<String>,
    pub scope: Option<String>,
    pub subject_token: Option<String>,
    pub subject_token_type: Option<OAuthSubjectTokenType>,
}
impl FluentRequest<'_, OauthTokenRequest> {
    ///Set the value of the audience field.
    pub fn audience(mut self, audience: &str) -> Self {
        self.params.audience = Some(audience.to_owned());
        self
    }
    ///Set the value of the client_secret field.
    pub fn client_secret(mut self, client_secret: &str) -> Self {
        self.params.client_secret = Some(client_secret.to_owned());
        self
    }
    ///Set the value of the refresh_token field.
    pub fn refresh_token(mut self, refresh_token: &str) -> Self {
        self.params.refresh_token = Some(refresh_token.to_owned());
        self
    }
    ///Set the value of the resource field.
    pub fn resource(mut self, resource: &str) -> Self {
        self.params.resource = Some(resource.to_owned());
        self
    }
    ///Set the value of the scope field.
    pub fn scope(mut self, scope: &str) -> Self {
        self.params.scope = Some(scope.to_owned());
        self
    }
    ///Set the value of the subject_token field.
    pub fn subject_token(mut self, subject_token: &str) -> Self {
        self.params.subject_token = Some(subject_token.to_owned());
        self
    }
    ///Set the value of the subject_token_type field.
    pub fn subject_token_type(
        mut self,
        subject_token_type: OAuthSubjectTokenType,
    ) -> Self {
        self.params.subject_token_type = Some(subject_token_type);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, OauthTokenRequest> {
    type Output = httpclient::InMemoryResult<crate::model::OAuthTokenResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/oauth/token";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.audience {
                r = r.json(serde_json::json!({ "audience" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.client_secret {
                r = r.json(serde_json::json!({ "client_secret" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "grant_type" : self.params.grant_type }));
            if let Some(ref unwrapped) = self.params.refresh_token {
                r = r.json(serde_json::json!({ "refresh_token" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.resource {
                r = r.json(serde_json::json!({ "resource" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.scope {
                r = r.json(serde_json::json!({ "scope" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.subject_token {
                r = r.json(serde_json::json!({ "subject_token" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.subject_token_type {
                r = r.json(serde_json::json!({ "subject_token_type" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Create or refresh an OAuth access token

`/oauth/token` issues an access token and refresh token depending on the `grant_type` provided. This endpoint supports `Content-Type: application/x-www-form-urlencoded` as well as JSON. The fields for the form are equivalent to the fields for JSON and conform to the OAuth 2.0 specification.

See endpoint docs at <https://plaid.com/docs/api/oauth/#oauthtoken>.*/
    pub fn oauth_token(
        &self,
        grant_type: OAuthGrantType,
    ) -> FluentRequest<'_, OauthTokenRequest> {
        FluentRequest {
            client: self,
            params: OauthTokenRequest {
                audience: None,
                client_secret: None,
                grant_type,
                refresh_token: None,
                resource: None,
                scope: None,
                subject_token: None,
                subject_token_type: None,
            },
        }
    }
}
