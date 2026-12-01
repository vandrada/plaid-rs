use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::transfer_return_recover`].

On request success, this will return a [`TransferReturnRecoverResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferReturnRecoverRequest {
    pub amount: String,
    pub idempotency_key: String,
    pub transfer_id: String,
}
impl FluentRequest<'_, TransferReturnRecoverRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, TransferReturnRecoverRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::TransferReturnRecoverResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/transfer/return/recover";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "amount" : self.params.amount }));
            r = r
                .json(
                    serde_json::json!(
                        { "idempotency_key" : self.params.idempotency_key }
                    ),
                );
            r = r.json(serde_json::json!({ "transfer_id" : self.params.transfer_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Report a return recovery

Use the `/transfer/return/recover` endpoint to notify Plaid that you have recovered some or all of the loss on a returned guaranteed transfer.

Recovery can be reported in full or in parts; the sum of recovered amounts across calls cannot exceed the guaranteed amount of the original transfer.

See endpoint docs at <https://plaid.com/docsnone>.*/
    pub fn transfer_return_recover(
        &self,
        amount: &str,
        idempotency_key: &str,
        transfer_id: &str,
    ) -> FluentRequest<'_, TransferReturnRecoverRequest> {
        FluentRequest {
            client: self,
            params: TransferReturnRecoverRequest {
                amount: amount.to_owned(),
                idempotency_key: idempotency_key.to_owned(),
                transfer_id: transfer_id.to_owned(),
            },
        }
    }
}
