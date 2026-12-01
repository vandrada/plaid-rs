use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::processor_investments_auth_get`].

On request success, this will return a [`ProcessorInvestmentsAuthGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessorInvestmentsAuthGetRequest {
    pub processor_token: String,
}
impl FluentRequest<'_, ProcessorInvestmentsAuthGetRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, ProcessorInvestmentsAuthGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::ProcessorInvestmentsAuthGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/processor/investments/auth/get";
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
    /**Get investment account authentication data

The `/processor/investments/auth/get` endpoint allows you to retrieve information about the account
authorized by a processor token, including account numbers, account owners, holdings, and data provenance information.

To receive Investments Auth webhooks for a processor token, set its webhook URL via the [`/processor/token/webhook/update`](https://plaid.com/docs/api/processor-partners/#processortokenwebhookupdate) endpoint.


See endpoint docs at <https://plaid.com/docs/api/processor-partners/#processorinvestmentsauthget>.*/
    pub fn processor_investments_auth_get(
        &self,
        processor_token: &str,
    ) -> FluentRequest<'_, ProcessorInvestmentsAuthGetRequest> {
        FluentRequest {
            client: self,
            params: ProcessorInvestmentsAuthGetRequest {
                processor_token: processor_token.to_owned(),
            },
        }
    }
}
