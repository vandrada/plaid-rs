use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::sandbox_fdx_consent_seed`].

On request success, this will return a [`SandboxFdxConsentSeedResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxFdxConsentSeedRequest {
    pub application_id: String,
    pub consent_id: Option<String>,
    pub customer_id: String,
}
impl FluentRequest<'_, SandboxFdxConsentSeedRequest> {
    ///Set the value of the consent_id field.
    pub fn consent_id(mut self, consent_id: &str) -> Self {
        self.params.consent_id = Some(consent_id.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, SandboxFdxConsentSeedRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::SandboxFdxConsentSeedResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/sandbox/fdx/consent/seed";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!({ "application_id" : self.params.application_id }),
                );
            if let Some(ref unwrapped) = self.params.consent_id {
                r = r.json(serde_json::json!({ "consent_id" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "customer_id" : self.params.customer_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Seed an FDX consent grant for a sandbox data partner

`/sandbox/fdx/consent/seed` creates a test FDX consent grant (and a backing Item) for a data provider's customer in Sandbox, so the FDX Consent API endpoints can be exercised end-to-end without a live data provider connection.

`customer_id` is the data provider's identifier for the end user and `application_id` identifies the data recipient application the consent is granted to; both are required. Optionally provide `consent_id` (a UUIDv4) to control the seeded grant's identifier; one is generated when omitted. The seeded grant is returned by `/fdx/consents` and `/fdx/consents/{consentId}`, and can be revoked via `/fdx/consents/{consentId}/revocation`.*/
    pub fn sandbox_fdx_consent_seed(
        &self,
        application_id: &str,
        customer_id: &str,
    ) -> FluentRequest<'_, SandboxFdxConsentSeedRequest> {
        FluentRequest {
            client: self,
            params: SandboxFdxConsentSeedRequest {
                application_id: application_id.to_owned(),
                consent_id: None,
                customer_id: customer_id.to_owned(),
            },
        }
    }
}
