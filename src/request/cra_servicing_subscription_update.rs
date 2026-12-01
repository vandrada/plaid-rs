use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{
    CraSubscriptionProductConfig,
    CraServicingSubscriptionUpdateRequestResettableFieldList,
};
/**You should use this struct via [`PlaidClient::cra_servicing_subscription_update`].

On request success, this will return a [`CraServicingSubscriptionUpdateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraServicingSubscriptionUpdateRequest {
    pub products: Option<Vec<CraSubscriptionProductConfig>>,
    pub reset_fields: Option<CraServicingSubscriptionUpdateRequestResettableFieldList>,
    pub subscription_id: String,
    pub webhook: Option<String>,
}
impl FluentRequest<'_, CraServicingSubscriptionUpdateRequest> {
    ///Set the value of the products field.
    pub fn products(mut self, products: Vec<CraSubscriptionProductConfig>) -> Self {
        self.params.products = Some(products);
        self
    }
    ///Set the value of the reset_fields field.
    pub fn reset_fields(
        mut self,
        reset_fields: CraServicingSubscriptionUpdateRequestResettableFieldList,
    ) -> Self {
        self.params.reset_fields = Some(reset_fields);
        self
    }
    ///Set the value of the webhook field.
    pub fn webhook(mut self, webhook: &str) -> Self {
        self.params.webhook = Some(webhook.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, CraServicingSubscriptionUpdateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CraServicingSubscriptionUpdateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/servicing/subscription/update";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.products {
                r = r.json(serde_json::json!({ "products" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.reset_fields {
                r = r.json(serde_json::json!({ "reset_fields" : unwrapped }));
            }
            r = r
                .json(
                    serde_json::json!(
                        { "subscription_id" : self.params.subscription_id }
                    ),
                );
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
    /**Update a CRA servicing subscription

`/cra/servicing/subscription/update` modifies an existing CRA servicing subscription. Fields left blank are unchanged; provided fields overwrite the current value. Use `reset_fields` to clear fields.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#craservicingsubscriptionupdate>.*/
    pub fn cra_servicing_subscription_update(
        &self,
        subscription_id: &str,
    ) -> FluentRequest<'_, CraServicingSubscriptionUpdateRequest> {
        FluentRequest {
            client: self,
            params: CraServicingSubscriptionUpdateRequest {
                products: None,
                reset_fields: None,
                subscription_id: subscription_id.to_owned(),
                webhook: None,
            },
        }
    }
}
