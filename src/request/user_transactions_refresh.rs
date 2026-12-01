use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::user_transactions_refresh`].

On request success, this will return a [`UserTransactionsRefreshResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserTransactionsRefreshRequest {
    pub user_id: String,
}
impl FluentRequest<'_, UserTransactionsRefreshRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, UserTransactionsRefreshRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::UserTransactionsRefreshResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user/transactions/refresh";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "user_id" : self.params.user_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Refresh user items for Transactions bundle

`/user/transactions/refresh` is an optional endpoint that initiates an on-demand extraction to fetch the newest transactions for a User using the Transactions bundle.
This bundle refreshes only the Transactions product data.
This endpoint is for clients who use the Transactions Insights bundle and want to proactively update all linked Items under a user.
The refresh may succeed or fail on a per-Item basis. Use the `results` array in the response to understand the outcome for each Item.

This endpoint is distinct from `/transactions/refresh`, which triggers a refresh for a single Item. Use `/user/transactions/refresh` to target all Items for a user instead.

See endpoint docs at <https://plaid.com/docs/api/products/transactions/#usertransactionsrefresh>.*/
    pub fn user_transactions_refresh(
        &self,
        user_id: &str,
    ) -> FluentRequest<'_, UserTransactionsRefreshRequest> {
        FluentRequest {
            client: self,
            params: UserTransactionsRefreshRequest {
                user_id: user_id.to_owned(),
            },
        }
    }
}
