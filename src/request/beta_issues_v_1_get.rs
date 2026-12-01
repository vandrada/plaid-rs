use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::beta_issues_v1_get`].

On request success, this will return a [`BetaIssuesV1GetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaIssuesV1GetRequest {
    pub issue_id: String,
}
impl FluentRequest<'_, BetaIssuesV1GetRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, BetaIssuesV1GetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::BetaIssuesV1GetResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/issues/v1/get";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "issue_id" : self.params.issue_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Get an issue

Retrieve the latest public details for a specific institution issue.

See endpoint docs at <https://plaid.com/docs/api/products/beta/#betaissuesv1get>.*/
    pub fn beta_issues_v1_get(
        &self,
        issue_id: &str,
    ) -> FluentRequest<'_, BetaIssuesV1GetRequest> {
        FluentRequest {
            client: self,
            params: BetaIssuesV1GetRequest {
                issue_id: issue_id.to_owned(),
            },
        }
    }
}
