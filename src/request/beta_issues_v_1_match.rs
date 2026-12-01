use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::BetaIssuesV1MatchIdentifierType;
/**You should use this struct via [`PlaidClient::beta_issues_v1_match`].

On request success, this will return a [`BetaIssuesV1MatchResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaIssuesV1MatchRequest {
    pub identifier: String,
    pub identifier_type: BetaIssuesV1MatchIdentifierType,
}
impl FluentRequest<'_, BetaIssuesV1MatchRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, BetaIssuesV1MatchRequest> {
    type Output = httpclient::InMemoryResult<crate::model::BetaIssuesV1MatchResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/issues/v1/match";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "identifier" : self.params.identifier }));
            r = r
                .json(
                    serde_json::json!(
                        { "identifier_type" : self.params.identifier_type }
                    ),
                );
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Match an Item to issues

Match a Plaid identifier to institution issues that affect it.

See endpoint docs at <https://plaid.com/docs/api/products/beta/#betaissuesv1match>.*/
    pub fn beta_issues_v1_match(
        &self,
        identifier: &str,
        identifier_type: BetaIssuesV1MatchIdentifierType,
    ) -> FluentRequest<'_, BetaIssuesV1MatchRequest> {
        FluentRequest {
            client: self,
            params: BetaIssuesV1MatchRequest {
                identifier: identifier.to_owned(),
                identifier_type,
            },
        }
    }
}
