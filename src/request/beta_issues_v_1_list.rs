use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::beta_issues_v1_list`].

On request success, this will return a [`BetaIssuesV1ListResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaIssuesV1ListRequest {
    pub institution_id: String,
}
impl FluentRequest<'_, BetaIssuesV1ListRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, BetaIssuesV1ListRequest> {
    type Output = httpclient::InMemoryResult<crate::model::BetaIssuesV1ListResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/issues/v1/list";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!({ "institution_id" : self.params.institution_id }),
                );
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**List institution issues

Retrieve high-severity issues for an institution.

See endpoint docs at <https://plaid.com/docs/api/products/beta/#betaissuesv1list>.*/
    pub fn beta_issues_v1_list(
        &self,
        institution_id: &str,
    ) -> FluentRequest<'_, BetaIssuesV1ListRequest> {
        FluentRequest {
            client: self,
            params: BetaIssuesV1ListRequest {
                institution_id: institution_id.to_owned(),
            },
        }
    }
}
