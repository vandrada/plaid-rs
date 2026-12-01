use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::business_verification_get`].

On request success, this will return a [`BusinessVerificationGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessVerificationGetRequest {
    pub business_verification_id: String,
}
impl FluentRequest<'_, BusinessVerificationGetRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, BusinessVerificationGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::BusinessVerificationGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/business_verification/get";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!(
                        { "business_verification_id" : self.params
                        .business_verification_id }
                    ),
                );
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Get a Business Verification

Retrieve the current state of a specific business verification.

See endpoint docs at <https://plaid.com/docs/api/products/business-verification/#businessverificationget>.*/
    pub fn business_verification_get(
        &self,
        business_verification_id: &str,
    ) -> FluentRequest<'_, BusinessVerificationGetRequest> {
        FluentRequest {
            client: self,
            params: BusinessVerificationGetRequest {
                business_verification_id: business_verification_id.to_owned(),
            },
        }
    }
}
