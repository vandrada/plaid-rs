use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::sandbox_payment_simulate`].

On request success, this will return a [`SandboxPaymentSimulateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxPaymentSimulateRequest {
    pub payment_id: String,
    pub status: String,
    pub webhook: String,
}
impl FluentRequest<'_, SandboxPaymentSimulateRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, SandboxPaymentSimulateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::SandboxPaymentSimulateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/sandbox/payment/simulate";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "payment_id" : self.params.payment_id }));
            r = r.json(serde_json::json!({ "status" : self.params.status }));
            r = r.json(serde_json::json!({ "webhook" : self.params.webhook }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Simulate a payment event in Sandbox

Use the `/sandbox/payment/simulate` endpoint to simulate various payment events in the Sandbox environment. This endpoint will trigger the corresponding payment status webhook.

See endpoint docs at <https://plaid.com/docs/api/sandbox/#sandboxpaymentsimulate>.*/
    pub fn sandbox_payment_simulate(
        &self,
        payment_id: &str,
        status: &str,
        webhook: &str,
    ) -> FluentRequest<'_, SandboxPaymentSimulateRequest> {
        FluentRequest {
            client: self,
            params: SandboxPaymentSimulateRequest {
                payment_id: payment_id.to_owned(),
                status: status.to_owned(),
                webhook: webhook.to_owned(),
            },
        }
    }
}
