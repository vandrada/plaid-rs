use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::user_transfer_limits_get`].

On request success, this will return a [`UserTransferLimitsGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserTransferLimitsGetRequest {
    pub user_id: String,
}
impl FluentRequest<'_, UserTransferLimitsGetRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, UserTransferLimitsGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::UserTransferLimitsGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user/transfer/limits/get";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "user_id" : self.params.user_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Retrieve a user's transfer limits

Retrieve the user's current Guaranteed ACH per-transaction limit and configured daily, weekly, and monthly ceilings. Amounts are returned as decimal strings in dollars with two decimal places and an ISO currency code. Access to this endpoint must be enabled for your client.

See endpoint docs at <https://plaid.com/docs/api/users/#usertransferlimitsget>.*/
    pub fn user_transfer_limits_get(
        &self,
        user_id: &str,
    ) -> FluentRequest<'_, UserTransferLimitsGetRequest> {
        FluentRequest {
            client: self,
            params: UserTransferLimitsGetRequest {
                user_id: user_id.to_owned(),
            },
        }
    }
}
