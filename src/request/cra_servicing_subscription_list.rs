use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::cra_servicing_subscription_list`].

On request success, this will return a [`CraServicingSubscriptionListResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraServicingSubscriptionListRequest {
    pub user_id: String,
}
impl FluentRequest<'_, CraServicingSubscriptionListRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, CraServicingSubscriptionListRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CraServicingSubscriptionListResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/servicing/subscription/list";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "user_id" : self.params.user_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**List a user's CRA servicing subscriptions

`/cra/servicing/subscription/list` returns all CRA servicing subscriptions for a user, across scopes.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#craservicingsubscriptionlist>.*/
    pub fn cra_servicing_subscription_list(
        &self,
        user_id: &str,
    ) -> FluentRequest<'_, CraServicingSubscriptionListRequest> {
        FluentRequest {
            client: self,
            params: CraServicingSubscriptionListRequest {
                user_id: user_id.to_owned(),
            },
        }
    }
}
