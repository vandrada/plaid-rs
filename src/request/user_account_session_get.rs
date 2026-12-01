use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::user_account_session_get`].

On request success, this will return a [`UserAccountSessionGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAccountSessionGetRequest {
    pub public_token: String,
}
impl FluentRequest<'_, UserAccountSessionGetRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, UserAccountSessionGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::UserAccountSessionGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user_account/session/get";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "public_token" : self.params.public_token }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Retrieve User Account

This endpoint returns user permissioned account data, including identity and Item access tokens, for use with [Plaid Layer](https://plaid.com/docs/layer). Note that end users are permitted to edit the prefilled identity data in the Link flow before sharing it with you; you should treat any identity data returned by this endpoint as user-submitted, unverified data. For a verification layer, you can add [Identity Verification](https://plaid.com/docs/identity-verification/) to your flow, or check the submitted identity data against bank account data from linked accounts using [Identity Match](https://plaid.com/docs/identity/#identity-match).

See endpoint docs at <https://plaid.com/docs/api/products/layer/#user_accountsessionget>.*/
    pub fn user_account_session_get(
        &self,
        public_token: &str,
    ) -> FluentRequest<'_, UserAccountSessionGetRequest> {
        FluentRequest {
            client: self,
            params: UserAccountSessionGetRequest {
                public_token: public_token.to_owned(),
            },
        }
    }
}
