use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::cashflow_report_insights_get`].

On request success, this will return a [`CashflowReportInsightsGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashflowReportInsightsGetRequest {
    pub access_token: String,
}
impl FluentRequest<'_, CashflowReportInsightsGetRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, CashflowReportInsightsGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CashflowReportInsightsGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cashflow_report/insights/get";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "access_token" : self.params.access_token }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Gets insights data in Cashflow Report

The `/cashflow_report/insights/get` endpoint retrieves insights data associated with an Item. Insights are only calculated on credit and depository accounts.

See endpoint docs at <https://plaid.com/docs/api/products/transactions/#cashflowReportInsightsGet>.*/
    pub fn cashflow_report_insights_get(
        &self,
        access_token: &str,
    ) -> FluentRequest<'_, CashflowReportInsightsGetRequest> {
        FluentRequest {
            client: self,
            params: CashflowReportInsightsGetRequest {
                access_token: access_token.to_owned(),
            },
        }
    }
}
