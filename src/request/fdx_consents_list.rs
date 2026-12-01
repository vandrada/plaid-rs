use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::FdxConsentGrantStatus;
/**You should use this struct via [`PlaidClient::fdx_consents_list`].

On request success, this will return a [`GetConsentsResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FdxConsentsListRequest {
    pub customer_id: String,
    pub status: Option<FdxConsentGrantStatus>,
}
impl FluentRequest<'_, FdxConsentsListRequest> {
    ///Set the value of the status field.
    pub fn status(mut self, status: FdxConsentGrantStatus) -> Self {
        self.params.status = Some(status);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, FdxConsentsListRequest> {
    type Output = httpclient::InMemoryResult<crate::model::GetConsentsResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/fdx/consents";
            let mut r = self.client.client.get(url);
            r = r.set_query(self.params);
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**List FDX consent grants for a customer

Returns zero or more consent grants associated with the given data provider customer, optionally filtered by status.*/
    pub fn fdx_consents_list(
        &self,
        customer_id: &str,
    ) -> FluentRequest<'_, FdxConsentsListRequest> {
        FluentRequest {
            client: self,
            params: FdxConsentsListRequest {
                customer_id: customer_id.to_owned(),
                status: None,
            },
        }
    }
}
