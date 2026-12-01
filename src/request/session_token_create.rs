use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::SessionTokenCreateRequestUser;
/**You should use this struct via [`PlaidClient::session_token_create`].

On request success, this will return a [`SessionTokenCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionTokenCreateRequest {
    pub android_package_name: Option<String>,
    pub redirect_uri: Option<String>,
    pub template_id: String,
    pub user: Option<SessionTokenCreateRequestUser>,
    pub user_id: Option<String>,
    pub webhook: Option<String>,
}
impl FluentRequest<'_, SessionTokenCreateRequest> {
    ///Set the value of the android_package_name field.
    pub fn android_package_name(mut self, android_package_name: &str) -> Self {
        self.params.android_package_name = Some(android_package_name.to_owned());
        self
    }
    ///Set the value of the redirect_uri field.
    pub fn redirect_uri(mut self, redirect_uri: &str) -> Self {
        self.params.redirect_uri = Some(redirect_uri.to_owned());
        self
    }
    ///Set the value of the user field.
    pub fn user(mut self, user: SessionTokenCreateRequestUser) -> Self {
        self.params.user = Some(user);
        self
    }
    ///Set the value of the user_id field.
    pub fn user_id(mut self, user_id: &str) -> Self {
        self.params.user_id = Some(user_id.to_owned());
        self
    }
    ///Set the value of the webhook field.
    pub fn webhook(mut self, webhook: &str) -> Self {
        self.params.webhook = Some(webhook.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, SessionTokenCreateRequest> {
    type Output = httpclient::InMemoryResult<crate::model::SessionTokenCreateResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/session/token/create";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.android_package_name {
                r = r.json(serde_json::json!({ "android_package_name" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.redirect_uri {
                r = r.json(serde_json::json!({ "redirect_uri" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "template_id" : self.params.template_id }));
            if let Some(ref unwrapped) = self.params.user {
                r = r.json(serde_json::json!({ "user" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.user_id {
                r = r.json(serde_json::json!({ "user_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.webhook {
                r = r.json(serde_json::json!({ "webhook" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Create a Link token for Layer

`/session/token/create` is used to create a Link token for Layer. The returned Link token is used as a parameter when initializing the Link SDK. For more details, see the [Link flow overview](https://plaid.com/docs/link/#link-flow-overview).

See endpoint docs at <https://plaid.com/docs/api/products/layer/#sessiontokencreate>.*/
    pub fn session_token_create(
        &self,
        template_id: &str,
    ) -> FluentRequest<'_, SessionTokenCreateRequest> {
        FluentRequest {
            client: self,
            params: SessionTokenCreateRequest {
                android_package_name: None,
                redirect_uri: None,
                template_id: template_id.to_owned(),
                user: None,
                user_id: None,
                webhook: None,
            },
        }
    }
}
