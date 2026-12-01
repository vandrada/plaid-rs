use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::user_remove`].

On request success, this will return a [`UserRemoveResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRemoveRequest {
    pub plaid_new_user_api_enabled: Option<bool>,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, UserRemoveRequest> {
    ///Set the value of the plaid_new_user_api_enabled field.
    pub fn plaid_new_user_api_enabled(
        mut self,
        plaid_new_user_api_enabled: bool,
    ) -> Self {
        self.params.plaid_new_user_api_enabled = Some(plaid_new_user_api_enabled);
        self
    }
    ///Set the value of the user_id field.
    pub fn user_id(mut self, user_id: &str) -> Self {
        self.params.user_id = Some(user_id.to_owned());
        self
    }
    ///Set the value of the user_token field.
    pub fn user_token(mut self, user_token: &str) -> Self {
        self.params.user_token = Some(user_token.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, UserRemoveRequest> {
    type Output = httpclient::InMemoryResult<crate::model::UserRemoveResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user/remove";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.plaid_new_user_api_enabled {
                r = r.header("Plaid-New-User-API-Enabled", &unwrapped.to_string());
            }
            if let Some(ref unwrapped) = self.params.user_id {
                r = r.json(serde_json::json!({ "user_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.user_token {
                r = r.json(serde_json::json!({ "user_token" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Remove user

`/user/remove` deletes a `user_id` or `user_token` and associated information, including any Items associated with the user.

See endpoint docs at <https://plaid.com/docs/api/users/#userremove>.*/
    pub fn user_remove(&self) -> FluentRequest<'_, UserRemoveRequest> {
        FluentRequest {
            client: self,
            params: UserRemoveRequest {
                plaid_new_user_api_enabled: None,
                user_id: None,
                user_token: None,
            },
        }
    }
}
