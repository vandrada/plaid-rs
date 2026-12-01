use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::AuthVerifyRequestNumbers;
/**You should use this struct via [`PlaidClient::auth_verify`].

On request success, this will return a [`AuthVerifyResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthVerifyRequest {
    pub legal_name: Option<String>,
    pub numbers: AuthVerifyRequestNumbers,
}
impl FluentRequest<'_, AuthVerifyRequest> {
    ///Set the value of the legal_name field.
    pub fn legal_name(mut self, legal_name: &str) -> Self {
        self.params.legal_name = Some(legal_name.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, AuthVerifyRequest> {
    type Output = httpclient::InMemoryResult<crate::model::AuthVerifyResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/auth/verify";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.legal_name {
                r = r.json(serde_json::json!({ "legal_name" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "numbers" : self.params.numbers }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Verify auth data

The `/auth/verify` endpoint verifies bank account and routing numbers and (optionally) account owner names against Plaid's database via [Database Auth](https://plaid.com/docs/auth/coverage/database-auth/). It can be used to verify account numbers that were not collected via the Plaid Link flow.

This endpoint is currently in Early Availability; contact sales or your Plaid account manager to request access.

See endpoint docs at <https://plaid.com/docs/api/products/auth/#authverify>.*/
    pub fn auth_verify(
        &self,
        numbers: AuthVerifyRequestNumbers,
    ) -> FluentRequest<'_, AuthVerifyRequest> {
        FluentRequest {
            client: self,
            params: AuthVerifyRequest {
                legal_name: None,
                numbers,
            },
        }
    }
}
