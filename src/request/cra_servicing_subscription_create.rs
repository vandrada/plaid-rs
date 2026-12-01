use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{CraSubscriptionCadence, CraSubscriptionProductConfig, CraReportScope};
/**You should use this struct via [`PlaidClient::cra_servicing_subscription_create`].

On request success, this will return a [`CraServicingSubscriptionCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraServicingSubscriptionCreateRequest {
    pub cadence: Option<CraSubscriptionCadence>,
    pub products: Vec<CraSubscriptionProductConfig>,
    pub scope: CraReportScope,
    pub user_id: String,
    pub webhook: Option<String>,
}
impl FluentRequest<'_, CraServicingSubscriptionCreateRequest> {
    ///Set the value of the cadence field.
    pub fn cadence(mut self, cadence: CraSubscriptionCadence) -> Self {
        self.params.cadence = Some(cadence);
        self
    }
    ///Set the value of the webhook field.
    pub fn webhook(mut self, webhook: &str) -> Self {
        self.params.webhook = Some(webhook.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, CraServicingSubscriptionCreateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CraServicingSubscriptionCreateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/servicing/subscription/create";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.cadence {
                r = r.json(serde_json::json!({ "cadence" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "products" : self.params.products }));
            r = r.json(serde_json::json!({ "scope" : self.params.scope }));
            r = r.json(serde_json::json!({ "user_id" : self.params.user_id }));
            if let Some(ref unwrapped) = self.params.webhook {
                r = r.json(serde_json::json!({ "webhook" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Create a CRA servicing subscription

`/cra/servicing/subscription/create` subscribes a user to CRA report-update webhooks for a given scope.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#craservicingsubscriptioncreate>.*/
    pub fn cra_servicing_subscription_create(
        &self,
        products: Vec<CraSubscriptionProductConfig>,
        scope: CraReportScope,
        user_id: &str,
    ) -> FluentRequest<'_, CraServicingSubscriptionCreateRequest> {
        FluentRequest {
            client: self,
            params: CraServicingSubscriptionCreateRequest {
                cadence: None,
                products,
                scope,
                user_id: user_id.to_owned(),
                webhook: None,
            },
        }
    }
}
