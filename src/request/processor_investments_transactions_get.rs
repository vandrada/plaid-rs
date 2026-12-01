use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::InvestmentsTransactionsGetRequestOptions;
/**You should use this struct via [`PlaidClient::processor_investments_transactions_get`].

On request success, this will return a [`ProcessorInvestmentsTransactionsGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessorInvestmentsTransactionsGetRequest {
    pub end_date: chrono::NaiveDate,
    pub options: Option<InvestmentsTransactionsGetRequestOptions>,
    pub processor_token: String,
    pub start_date: chrono::NaiveDate,
}
impl FluentRequest<'_, ProcessorInvestmentsTransactionsGetRequest> {
    ///Set the value of the options field.
    pub fn options(mut self, options: InvestmentsTransactionsGetRequestOptions) -> Self {
        self.params.options = Some(options);
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, ProcessorInvestmentsTransactionsGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::ProcessorInvestmentsTransactionsGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/processor/investments/transactions/get";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "end_date" : self.params.end_date }));
            if let Some(ref unwrapped) = self.params.options {
                r = r.json(serde_json::json!({ "options" : unwrapped }));
            }
            r = r
                .json(
                    serde_json::json!(
                        { "processor_token" : self.params.processor_token }
                    ),
                );
            r = r.json(serde_json::json!({ "start_date" : self.params.start_date }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Get investment transactions data

The `/processor/investments/transactions/get` endpoint allows developers to retrieve up to 24 months of user-authorized transaction data for the investment account associated with the processor token.

Transactions are returned in reverse-chronological order, and the sequence of transaction ordering is stable and will not shift.

Due to the potentially large number of investment transactions associated with the account, results are paginated. Manipulate the count and offset parameters in conjunction with the `total_investment_transactions` response body field to fetch all available investment transactions.

Note that Investments does not have a webhook to indicate when initial transaction data has loaded (unless you use the `async_update` option). Instead, if transactions data is not ready when `/processor/investments/transactions/get` is first called, Plaid will wait for the data. For this reason, calling `/processor/investments/transactions/get` immediately after Link may take up to one to two minutes to return.

Data returned by the asynchronous investments extraction flow (when `async_update` is set to true) may not be immediately available to `/processor/investments/transactions/get`. To be alerted when the data is ready to be fetched, listen for the `HISTORICAL_UPDATE` webhook. If no investments history is ready when `/processor/investments/transactions/get` is called, it will return a `PRODUCT_NOT_READY` error.

To receive Investments Transactions webhooks for a processor token, set its webhook URL via the [`/processor/token/webhook/update`](https://plaid.com/docs/api/processor-partners/#processortokenwebhookupdate) endpoint.

See endpoint docs at <https://plaid.com/docs/api/processor-partners/#processorinvestmentstransactionsget>.*/
    pub fn processor_investments_transactions_get(
        &self,
        end_date: chrono::NaiveDate,
        processor_token: &str,
        start_date: chrono::NaiveDate,
    ) -> FluentRequest<'_, ProcessorInvestmentsTransactionsGetRequest> {
        FluentRequest {
            client: self,
            params: ProcessorInvestmentsTransactionsGetRequest {
                end_date,
                options: None,
                processor_token: processor_token.to_owned(),
                start_date,
            },
        }
    }
}
