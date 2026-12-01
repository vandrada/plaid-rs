use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::TransferFundingAccountWithDisplayName;
/**You should use this struct via [`PlaidClient::transfer_originator_funding_account_create`].

On request success, this will return a [`TransferOriginatorFundingAccountCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferOriginatorFundingAccountCreateRequest {
    pub funding_account: TransferFundingAccountWithDisplayName,
    pub originator_client_id: String,
}
impl FluentRequest<'_, TransferOriginatorFundingAccountCreateRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, TransferOriginatorFundingAccountCreateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::TransferOriginatorFundingAccountCreateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/transfer/originator/funding_account/create";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!(
                        { "funding_account" : self.params.funding_account }
                    ),
                );
            r = r
                .json(
                    serde_json::json!(
                        { "originator_client_id" : self.params.originator_client_id }
                    ),
                );
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Create a new funding account for an originator

Use the `/transfer/originator/funding_account/create` endpoint to create a new funding account for the originator.

See endpoint docs at <https://plaid.com/docs/api/products/transfer/platform-payments/#transferoriginatorfunding_accountcreate>.*/
    pub fn transfer_originator_funding_account_create(
        &self,
        funding_account: TransferFundingAccountWithDisplayName,
        originator_client_id: &str,
    ) -> FluentRequest<'_, TransferOriginatorFundingAccountCreateRequest> {
        FluentRequest {
            client: self,
            params: TransferOriginatorFundingAccountCreateRequest {
                funding_account,
                originator_client_id: originator_client_id.to_owned(),
            },
        }
    }
}
