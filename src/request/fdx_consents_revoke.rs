use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{FdxPartyType, FdxUpdateReason};
/**You should use this struct via [`PlaidClient::fdx_consents_revoke`].

On request success, this will return a [`()`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FdxConsentsRevokeRequest {
    pub consent_id: String,
    pub initiator: FdxPartyType,
    pub other_reason: Option<String>,
    pub reason: FdxUpdateReason,
    pub updated_time: Option<chrono::DateTime<chrono::Utc>>,
}
impl FluentRequest<'_, FdxConsentsRevokeRequest> {
    ///Set the value of the other_reason field.
    pub fn other_reason(mut self, other_reason: &str) -> Self {
        self.params.other_reason = Some(other_reason.to_owned());
        self
    }
    ///Set the value of the updated_time field.
    pub fn updated_time(mut self, updated_time: chrono::DateTime<chrono::Utc>) -> Self {
        self.params.updated_time = Some(updated_time);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, FdxConsentsRevokeRequest> {
    type Output = httpclient::InMemoryResult<()>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = &format!(
                "/fdx/consents/{consent_id}/revocation", consent_id = self.params
                .consent_id
            );
            let mut r = self.client.client.put(url);
            r = r.json(serde_json::json!({ "initiator" : self.params.initiator }));
            if let Some(ref unwrapped) = self.params.other_reason {
                r = r.json(serde_json::json!({ "otherReason" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "reason" : self.params.reason }));
            if let Some(ref unwrapped) = self.params.updated_time {
                r = r.json(serde_json::json!({ "updatedTime" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Revoke FDX consent grant

Revokes a consent grant, ending the data recipient's ongoing access to the customer's data.*/
    pub fn fdx_consents_revoke(
        &self,
        consent_id: &str,
        initiator: FdxPartyType,
        reason: FdxUpdateReason,
    ) -> FluentRequest<'_, FdxConsentsRevokeRequest> {
        FluentRequest {
            client: self,
            params: FdxConsentsRevokeRequest {
                consent_id: consent_id.to_owned(),
                initiator,
                other_reason: None,
                reason,
                updated_time: None,
            },
        }
    }
}
