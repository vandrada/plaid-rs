use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::user_get`].

On request success, this will return a [`UserGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserGetRequest {
    pub plaid_new_user_api_enabled: Option<bool>,
    pub user_id: String,
}
impl FluentRequest<'_, UserGetRequest> {
    ///Set the value of the plaid_new_user_api_enabled field.
    pub fn plaid_new_user_api_enabled(
        mut self,
        plaid_new_user_api_enabled: bool,
    ) -> Self {
        self.params.plaid_new_user_api_enabled = Some(plaid_new_user_api_enabled);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, UserGetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::UserGetResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user/get";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.plaid_new_user_api_enabled {
                r = r.header("Plaid-New-User-API-Enabled", &unwrapped.to_string());
            }
            r = r.json(serde_json::json!({ "user_id" : self.params.user_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Retrieve user identity and information

Get user details using a `user_id`. This endpoint only supports users that were created on the new user API flow, without a `user_token`. For more details, see [New User APIs](https://plaid.com/docs/api/users/user-apis).

See endpoint docs at <https://plaid.com/docs/api/users/#userget>.*/
    pub fn user_get(&self, user_id: &str) -> FluentRequest<'_, UserGetRequest> {
        FluentRequest {
            client: self,
            params: UserGetRequest {
                plaid_new_user_api_enabled: None,
                user_id: user_id.to_owned(),
            },
        }
    }
}
