use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::CashFlowUpdatesEventWebhookCodes;
/**You should use this struct via [`PlaidClient::sandbox_cra_cashflow_updates_update`].

On request success, this will return a [`SandboxCraCashflowUpdatesUpdateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxCraCashflowUpdatesUpdateRequest {
    pub user_id: Option<String>,
    pub user_token: Option<String>,
    pub webhook_codes: Option<Vec<CashFlowUpdatesEventWebhookCodes>>,
}
impl FluentRequest<'_, SandboxCraCashflowUpdatesUpdateRequest> {
    ///Set the value of the user_id field.
    pub fn user_id(mut self, user_id: &str) -> Self {
        self.params.user_id = Some(user_id.to_owned());
        self
    }
    ///Set the value of the user_token field.
    pub fn user_token(mut self, user_token: &str) -> Self {
        self.params.user_token = Some(user_token.to_owned());
        self
    }
    ///Set the value of the webhook_codes field.
    pub fn webhook_codes(
        mut self,
        webhook_codes: Vec<CashFlowUpdatesEventWebhookCodes>,
    ) -> Self {
        self.params.webhook_codes = Some(webhook_codes);
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, SandboxCraCashflowUpdatesUpdateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::SandboxCraCashflowUpdatesUpdateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/sandbox/cra/cashflow_updates/update";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.user_id {
                r = r.json(serde_json::json!({ "user_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.user_token {
                r = r.json(serde_json::json!({ "user_token" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.webhook_codes {
                r = r.json(serde_json::json!({ "webhook_codes" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Trigger an update for Cash Flow Updates

Use the `/sandbox/cra/cashflow_updates/update` endpoint to manually trigger an update for the legacy Cash Flow Updates product in the Sandbox environment. To simulate a report generation for a CRA Servicing subscription, use `/sandbox/cra/servicing/simulate`.

See endpoint docs at <https://plaid.com/docs/api/sandbox/#sandboxcracashflow_updatesupdate>.*/
    pub fn sandbox_cra_cashflow_updates_update(
        &self,
    ) -> FluentRequest<'_, SandboxCraCashflowUpdatesUpdateRequest> {
        FluentRequest {
            client: self,
            params: SandboxCraCashflowUpdatesUpdateRequest {
                user_id: None,
                user_token: None,
                webhook_codes: None,
            },
        }
    }
}
