use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::cra_servicing_subscription_get`].

On request success, this will return a [`CraServicingSubscriptionGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraServicingSubscriptionGetRequest {
    pub subscription_id: String,
}
impl FluentRequest<'_, CraServicingSubscriptionGetRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, CraServicingSubscriptionGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CraServicingSubscriptionGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/servicing/subscription/get";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!(
                        { "subscription_id" : self.params.subscription_id }
                    ),
                );
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Get a CRA servicing subscription

`/cra/servicing/subscription/get` returns the CRA servicing subscription identified by `subscription_id`.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#craservicingsubscriptionget>.*/
    pub fn cra_servicing_subscription_get(
        &self,
        subscription_id: &str,
    ) -> FluentRequest<'_, CraServicingSubscriptionGetRequest> {
        FluentRequest {
            client: self,
            params: CraServicingSubscriptionGetRequest {
                subscription_id: subscription_id.to_owned(),
            },
        }
    }
}
