use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::fdx_consents_get`].

On request success, this will return a [`FdxConsentGrant`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FdxConsentsGetRequest {
    pub consent_id: String,
}
impl FluentRequest<'_, FdxConsentsGetRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, FdxConsentsGetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::FdxConsentGrant>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = &format!(
                "/fdx/consents/{consent_id}", consent_id = self.params.consent_id
            );
            let mut r = self.client.client.get(url);
            r = r.set_query(self.params);
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Get FDX consent grant

Returns a consent grant by its identifier.*/
    pub fn fdx_consents_get(
        &self,
        consent_id: &str,
    ) -> FluentRequest<'_, FdxConsentsGetRequest> {
        FluentRequest {
            client: self,
            params: FdxConsentsGetRequest {
                consent_id: consent_id.to_owned(),
            },
        }
    }
}
