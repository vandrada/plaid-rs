use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::SandboxCraServicingSimulateRequestOptions;
/**You should use this struct via [`PlaidClient::sandbox_cra_servicing_simulate`].

On request success, this will return a [`SandboxCraServicingSimulateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxCraServicingSimulateRequest {
    pub options: Option<SandboxCraServicingSimulateRequestOptions>,
    pub subscription_id: String,
    pub user_id: Option<String>,
}
impl FluentRequest<'_, SandboxCraServicingSimulateRequest> {
    ///Set the value of the options field.
    pub fn options(
        mut self,
        options: SandboxCraServicingSimulateRequestOptions,
    ) -> Self {
        self.params.options = Some(options);
        self
    }
    ///Set the value of the user_id field.
    pub fn user_id(mut self, user_id: &str) -> Self {
        self.params.user_id = Some(user_id.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, SandboxCraServicingSimulateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::SandboxCraServicingSimulateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/sandbox/cra/servicing/simulate";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.options {
                r = r.json(serde_json::json!({ "options" : unwrapped }));
            }
            r = r
                .json(
                    serde_json::json!(
                        { "subscription_id" : self.params.subscription_id }
                    ),
                );
            if let Some(ref unwrapped) = self.params.user_id {
                r = r.json(serde_json::json!({ "user_id" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Simulate a CRA Servicing report

Use the `/sandbox/cra/servicing/simulate` endpoint to synchronously seed a CRA Servicing report in the Sandbox environment and return a `report_id` that can be fetched via `/cra/check_report/base_report/get` or `/cra/check_report/income_insights/get`. This endpoint also fires a `CRA_REPORT_UPDATED` webhook, mirroring the notification a live subscription would emit.

See endpoint docs at <https://plaid.com/docs/api/sandbox/#sandboxcraservicingsimulate>.*/
    pub fn sandbox_cra_servicing_simulate(
        &self,
        subscription_id: &str,
    ) -> FluentRequest<'_, SandboxCraServicingSimulateRequest> {
        FluentRequest {
            client: self,
            params: SandboxCraServicingSimulateRequest {
                options: None,
                subscription_id: subscription_id.to_owned(),
                user_id: None,
            },
        }
    }
}
