use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{ProtectModelInputs, ProtectUser};
/**You should use this struct via [`PlaidClient::protect_compute`].

On request success, this will return a [`ProtectComputeResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectComputeRequest {
    pub model: String,
    pub model_inputs: Option<ProtectModelInputs>,
    pub user: ProtectUser,
}
impl FluentRequest<'_, ProtectComputeRequest> {
    ///Set the value of the model_inputs field.
    pub fn model_inputs(mut self, model_inputs: ProtectModelInputs) -> Self {
        self.params.model_inputs = Some(model_inputs);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, ProtectComputeRequest> {
    type Output = httpclient::InMemoryResult<crate::model::ProtectComputeResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/protect/compute";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "model" : self.params.model }));
            if let Some(ref unwrapped) = self.params.model_inputs {
                r = r.json(serde_json::json!({ "model_inputs" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "user" : self.params.user }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Compute Protect Trust Index scores and subscores

Compute a Protect Trust Index score for a user. The model selected determines what is scored and what additional fields the response contains. For example, `ti-link-session-3-<client>` scores a completed Link session for fraud risk; `cash-advance-ongoing-<client>-1.0` scores repayment risk for a cash advance, additionally populating per-amount-bucket subscores. Cash-advance models require that the user have a Plaid Item with Transactions enabled, or an Assets Report, before scoring.

The endpoint returns HTTP 400 with `error_type` = `INVALID_REQUEST` and `error_code` = `FAILED_PRECONDITION` when a required precondition is not met: for link-session models, when the Link session has not completed; for cash-advance models, when the user has not successfully linked any Item. For device-session models, the endpoint may return retryable `error_code` = `SESSION_NOT_READY` until the Protect SDK has delivered device data for the session.

See endpoint docs at <https://plaid.com/docs/api/products/protect/#protectcompute>.*/
    pub fn protect_compute(
        &self,
        model: &str,
        user: ProtectUser,
    ) -> FluentRequest<'_, ProtectComputeRequest> {
        FluentRequest {
            client: self,
            params: ProtectComputeRequest {
                model: model.to_owned(),
                model_inputs: None,
                user,
            },
        }
    }
}
