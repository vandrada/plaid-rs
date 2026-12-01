use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::fdx_consents_revocation_get`].

On request success, this will return a [`FdxConsentRevocations`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FdxConsentsRevocationGetRequest {
    pub consent_id: String,
}
impl FluentRequest<'_, FdxConsentsRevocationGetRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, FdxConsentsRevocationGetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::FdxConsentRevocations>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = &format!(
                "/fdx/consents/{consent_id}/revocation", consent_id = self.params
                .consent_id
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
    /**Retrieve FDX consent grant revocation records

Returns the revocation history of a consent grant.*/
    pub fn fdx_consents_revocation_get(
        &self,
        consent_id: &str,
    ) -> FluentRequest<'_, FdxConsentsRevocationGetRequest> {
        FluentRequest {
            client: self,
            params: FdxConsentsRevocationGetRequest {
                consent_id: consent_id.to_owned(),
            },
        }
    }
}
