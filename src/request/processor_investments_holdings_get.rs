use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::processor_investments_holdings_get`].

On request success, this will return a [`ProcessorInvestmentsHoldingsGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessorInvestmentsHoldingsGetRequest {
    pub processor_token: String,
}
impl FluentRequest<'_, ProcessorInvestmentsHoldingsGetRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, ProcessorInvestmentsHoldingsGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::ProcessorInvestmentsHoldingsGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/processor/investments/holdings/get";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!(
                        { "processor_token" : self.params.processor_token }
                    ),
                );
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Retrieve Investment Holdings

This endpoint returns the stock position data of the account associated with a given processor token.


See endpoint docs at <https://plaid.com/docs/api/processor-partners/#processorinvestmentsholdingsget>.*/
    pub fn processor_investments_holdings_get(
        &self,
        processor_token: &str,
    ) -> FluentRequest<'_, ProcessorInvestmentsHoldingsGetRequest> {
        FluentRequest {
            client: self,
            params: ProcessorInvestmentsHoldingsGetRequest {
                processor_token: processor_token.to_owned(),
            },
        }
    }
}
