use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{
    BusinessVerificationCreateRequestBusiness, BusinessVerificationCreateRequestOptions,
};
/**You should use this struct via [`PlaidClient::business_verification_create`].

On request success, this will return a [`BusinessVerificationCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessVerificationCreateRequest {
    pub business: BusinessVerificationCreateRequestBusiness,
    pub client_user_id: String,
    pub options: Option<BusinessVerificationCreateRequestOptions>,
}
impl FluentRequest<'_, BusinessVerificationCreateRequest> {
    ///Set the value of the options field.
    pub fn options(mut self, options: BusinessVerificationCreateRequestOptions) -> Self {
        self.params.options = Some(options);
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, BusinessVerificationCreateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::BusinessVerificationCreateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/business_verification/create";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "business" : self.params.business }));
            r = r
                .json(
                    serde_json::json!({ "client_user_id" : self.params.client_user_id }),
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
    /**Create a Business Verification

Create a new business verification to check a business's identity and risk profile.

See endpoint docs at <https://plaid.com/docs/api/products/business-verification/#businessverificationcreate>.*/
    pub fn business_verification_create(
        &self,
        business: BusinessVerificationCreateRequestBusiness,
        client_user_id: &str,
    ) -> FluentRequest<'_, BusinessVerificationCreateRequest> {
        FluentRequest {
            client: self,
            params: BusinessVerificationCreateRequest {
                business,
                client_user_id: client_user_id.to_owned(),
                options: None,
            },
        }
    }
}
