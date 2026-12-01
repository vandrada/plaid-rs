use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::CustomSandboxTransaction;
/**You should use this struct via [`PlaidClient::sandbox_transactions_create`].

On request success, this will return a [`SandboxTransactionsCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxTransactionsCreateRequest {
    pub access_token: String,
    pub transactions: Vec<CustomSandboxTransaction>,
}
impl FluentRequest<'_, SandboxTransactionsCreateRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, SandboxTransactionsCreateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::SandboxTransactionsCreateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/sandbox/transactions/create";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "access_token" : self.params.access_token }));
            r = r.json(serde_json::json!({ "transactions" : self.params.transactions }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Create sandbox transactions

Use the `/sandbox/transactions/create` endpoint to create new transactions for an existing Item. This endpoint can be used to add up to 10 transactions to any Item at a time.

This endpoint can be used with any Item created in the Sandbox environment. Added transactions persist across subsequent calls to `/transactions/get` and `/transactions/sync`.

Each transaction is added to the account named by its `account_id`. When `account_id` is omitted, the transaction is added to the Item's checking account, or, for a custom Sandbox user, to the first depository account listed in its `override_accounts`, or its first account if it has no depository account.

See endpoint docs at <https://plaid.com/docs/api/sandbox/#sandboxtransactionscreate>.*/
    pub fn sandbox_transactions_create(
        &self,
        access_token: &str,
        transactions: Vec<CustomSandboxTransaction>,
    ) -> FluentRequest<'_, SandboxTransactionsCreateRequest> {
        FluentRequest {
            client: self,
            params: SandboxTransactionsCreateRequest {
                access_token: access_token.to_owned(),
                transactions,
            },
        }
    }
}
