use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::CashflowReportGetRequestOptions;
/**You should use this struct via [`PlaidClient::cashflow_report_get`].

On request success, this will return a [`CashflowReportGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashflowReportGetRequest {
    pub access_token: String,
    pub count: Option<i64>,
    pub cursor: Option<String>,
    pub days_requested: i64,
    pub options: Option<CashflowReportGetRequestOptions>,
}
impl FluentRequest<'_, CashflowReportGetRequest> {
    ///Set the value of the count field.
    pub fn count(mut self, count: i64) -> Self {
        self.params.count = Some(count);
        self
    }
    ///Set the value of the cursor field.
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.params.cursor = Some(cursor.to_owned());
        self
    }
    ///Set the value of the options field.
    pub fn options(mut self, options: CashflowReportGetRequestOptions) -> Self {
        self.params.options = Some(options);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, CashflowReportGetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::CashflowReportGetResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cashflow_report/get";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "access_token" : self.params.access_token }));
            if let Some(ref unwrapped) = self.params.count {
                r = r.json(serde_json::json!({ "count" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.cursor {
                r = r.json(serde_json::json!({ "cursor" : unwrapped }));
            }
            r = r
                .json(
                    serde_json::json!({ "days_requested" : self.params.days_requested }),
                );
            if let Some(ref unwrapped) = self.params.options {
                r = r.json(serde_json::json!({ "options" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Gets transaction data in `cashflow_report`

The `/cashflow_report/get` endpoint retrieves transactions data associated with an Item. Transactions data is standardized across financial institutions.
Transactions are returned in reverse-chronological order, and the sequence of transaction ordering is stable and will not shift. Transactions are not immutable and can also be removed altogether by the institution; a removed transaction will no longer appear in `/cashflow_report/get`.  For more details, see [Pending and posted transactions](https://plaid.com/docs/transactions/transactions-data/#pending-and-posted-transactions).
Due to the potentially large number of transactions associated with an Item, results are paginated. Manipulate the `count` and `cursor` parameters in conjunction with the `has_more` response body field to fetch all available transactions.
Note that data isn't likely to be immediately available to `/cashflow_report/get`. Plaid will begin to prepare transactions data upon Item link, if Link was initialized with `cashflow_report`, or if it wasn't, upon the first call to `/cashflow_report/refresh`. To be alerted when transaction data is ready to be fetched, listen for the `CASHFLOW_REPORT_READY` webhook.

See endpoint docs at <https://plaid.com/docs/api/products/transactions/#cashflowReportGet>.*/
    pub fn cashflow_report_get(
        &self,
        access_token: &str,
        days_requested: i64,
    ) -> FluentRequest<'_, CashflowReportGetRequest> {
        FluentRequest {
            client: self,
            params: CashflowReportGetRequest {
                access_token: access_token.to_owned(),
                count: None,
                cursor: None,
                days_requested,
                options: None,
            },
        }
    }
}
