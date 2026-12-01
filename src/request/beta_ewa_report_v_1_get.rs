use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::beta_ewa_report_v1_get`].

On request success, this will return a [`BetaEwaReportV1GetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaEwaReportV1GetRequest {
    pub access_token: String,
}
impl FluentRequest<'_, BetaEwaReportV1GetRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, BetaEwaReportV1GetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::BetaEwaReportV1GetResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/ewa_report/v1/get";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "access_token" : self.params.access_token }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Get EWA Score Report

The `/beta/ewa_report/v1/get` endpoint provides an Earned Wage Access (EWA) score that quantifies the delinquency risk associated with a given item. The score is derived from a combination of cashflow patterns and network-based behavioral features.

The response returns a list of EWA scores, where each score corresponds to a potential advance amount range. These scores estimate the likelihood of repayment for advances within that range.

Score range: 1-99

Interpretation: Higher scores indicate a greater likelihood of repayment.

This endpoint enables clients to assess repayment risk and make data-driven decisions when determining eligibility or limits for earned wage advances.

See endpoint docs at <https://plaid.com/docs/api/products/beta/#betaewareportv1get>.*/
    pub fn beta_ewa_report_v1_get(
        &self,
        access_token: &str,
    ) -> FluentRequest<'_, BetaEwaReportV1GetRequest> {
        FluentRequest {
            client: self,
            params: BetaEwaReportV1GetRequest {
                access_token: access_token.to_owned(),
            },
        }
    }
}
