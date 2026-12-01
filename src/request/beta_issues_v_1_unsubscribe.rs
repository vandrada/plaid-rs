use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::beta_issues_v1_unsubscribe`].

On request success, this will return a [`BetaIssuesV1UnsubscribeResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaIssuesV1UnsubscribeRequest {
    pub issue_id: String,
}
impl FluentRequest<'_, BetaIssuesV1UnsubscribeRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, BetaIssuesV1UnsubscribeRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::BetaIssuesV1UnsubscribeResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/issues/v1/unsubscribe";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "issue_id" : self.params.issue_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Unsubscribe from an issue

Remove the client's subscription to resolution notifications for an institution issue. This removes the client's single subscription for that issue, identified by the issue alone.

See endpoint docs at <https://plaid.com/docs/api/products/beta/#betaissuesv1unsubscribe>.*/
    pub fn beta_issues_v1_unsubscribe(
        &self,
        issue_id: &str,
    ) -> FluentRequest<'_, BetaIssuesV1UnsubscribeRequest> {
        FluentRequest {
            client: self,
            params: BetaIssuesV1UnsubscribeRequest {
                issue_id: issue_id.to_owned(),
            },
        }
    }
}
