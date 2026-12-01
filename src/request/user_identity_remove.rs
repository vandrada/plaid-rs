use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::user_identity_remove`].

On request success, this will return a [`UserIdentityRemoveResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserIdentityRemoveRequest {
    pub plaid_new_user_api_enabled: Option<bool>,
    pub user_id: String,
}
impl FluentRequest<'_, UserIdentityRemoveRequest> {
    ///Set the value of the plaid_new_user_api_enabled field.
    pub fn plaid_new_user_api_enabled(
        mut self,
        plaid_new_user_api_enabled: bool,
    ) -> Self {
        self.params.plaid_new_user_api_enabled = Some(plaid_new_user_api_enabled);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, UserIdentityRemoveRequest> {
    type Output = httpclient::InMemoryResult<crate::model::UserIdentityRemoveResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user/identity/remove";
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
    /**Remove user identity data

This endpoint allows customers to explicitly purge identity/PII data provided to Plaid for a given user. This is not exposed to customers by default, as it is meant for special scenarios or requests, but Plaid is obligated to enable customers to delete PII provided to us.

See endpoint docs at <https://plaid.com/docs/api/users/#useridentityremove>.*/
    pub fn user_identity_remove(
        &self,
        user_id: &str,
    ) -> FluentRequest<'_, UserIdentityRemoveRequest> {
        FluentRequest {
            client: self,
            params: UserIdentityRemoveRequest {
                plaid_new_user_api_enabled: None,
                user_id: user_id.to_owned(),
            },
        }
    }
}
