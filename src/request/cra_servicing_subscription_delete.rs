use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::cra_servicing_subscription_delete`].

On request success, this will return a [`CraServicingSubscriptionDeleteResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraServicingSubscriptionDeleteRequest {
    pub subscription_id: String,
}
impl FluentRequest<'_, CraServicingSubscriptionDeleteRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, CraServicingSubscriptionDeleteRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CraServicingSubscriptionDeleteResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/servicing/subscription/delete";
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
    /**Delete a CRA servicing subscription

`/cra/servicing/subscription/delete` removes the CRA servicing subscription identified by `subscription_id`.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#craservicingsubscriptiondelete>.*/
    pub fn cra_servicing_subscription_delete(
        &self,
        subscription_id: &str,
    ) -> FluentRequest<'_, CraServicingSubscriptionDeleteRequest> {
        FluentRequest {
            client: self,
            params: CraServicingSubscriptionDeleteRequest {
                subscription_id: subscription_id.to_owned(),
            },
        }
    }
}
