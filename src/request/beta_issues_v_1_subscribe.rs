use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::beta_issues_v1_subscribe`].

On request success, this will return a [`BetaIssuesV1SubscribeResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaIssuesV1SubscribeRequest {
    pub issue_id: String,
    pub webhook: String,
}
impl FluentRequest<'_, BetaIssuesV1SubscribeRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, BetaIssuesV1SubscribeRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::BetaIssuesV1SubscribeResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/issues/v1/subscribe";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "issue_id" : self.params.issue_id }));
            r = r.json(serde_json::json!({ "webhook" : self.params.webhook }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Subscribe to an issue

Subscribe a webhook URL to resolution notifications for an institution issue. A client has a single subscription per issue, so subscribing again for the same issue overwrites the previously registered webhook URL.

See endpoint docs at <https://plaid.com/docs/api/products/beta/#betaissuesv1subscribe>.*/
    pub fn beta_issues_v1_subscribe(
        &self,
        issue_id: &str,
        webhook: &str,
    ) -> FluentRequest<'_, BetaIssuesV1SubscribeRequest> {
        FluentRequest {
            client: self,
            params: BetaIssuesV1SubscribeRequest {
                issue_id: issue_id.to_owned(),
                webhook: webhook.to_owned(),
            },
        }
    }
}
