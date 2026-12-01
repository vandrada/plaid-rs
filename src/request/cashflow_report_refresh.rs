use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::cashflow_report_refresh`].

On request success, this will return a [`CashflowReportRefreshResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashflowReportRefreshRequest {
    pub access_token: String,
    pub days_requested: i64,
}
impl FluentRequest<'_, CashflowReportRefreshRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, CashflowReportRefreshRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CashflowReportRefreshResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cashflow_report/refresh";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "access_token" : self.params.access_token }));
            r = r
                .json(
                    serde_json::json!({ "days_requested" : self.params.days_requested }),
                );
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Refresh transaction data in `cashflow_report`

`/cashflow_report/refresh` is an endpoint that initiates an on-demand extraction to fetch the newest transactions for an Item (given an `item_id`). The Item must already have Cashflow Report added as a product in order to call `/cashflow_report/refresh`.

After calling `/cashflow_report/refresh`, Plaid will fire a webhook `CASHFLOW_REPORT_READY` alerting clients that new transactions data can then be ingested via `/cashflow_report/get` or the webhook will contain an error code informing there was an error in refreshing transactions data.

Note that the `/cashflow_report/refresh` endpoint is not supported for Capital One (`ins_128026`) non-depository accounts and will result in a `PRODUCTS_NOT_SUPPORTED` error if called on an Item that contains only non-depository accounts from that institution.

As this endpoint triggers a synchronous request for fresh data, latency may be higher than for other Plaid endpoints (typically less than 10 seconds, but up to 30 seconds or more). If you encounter errors, you may find it necessary to adjust your timeout period for requests.

See endpoint docs at <https://plaid.com/docs/api/products/transactions/#cashflowReportRefresh>.*/
    pub fn cashflow_report_refresh(
        &self,
        access_token: &str,
        days_requested: i64,
    ) -> FluentRequest<'_, CashflowReportRefreshRequest> {
        FluentRequest {
            client: self,
            params: CashflowReportRefreshRequest {
                access_token: access_token.to_owned(),
                days_requested,
            },
        }
    }
}
