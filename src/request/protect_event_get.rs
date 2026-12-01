use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::protect_event_get`].

On request success, this will return a [`ProtectEventGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectEventGetRequest {
    pub event_id: String,
}
impl FluentRequest<'_, ProtectEventGetRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, ProtectEventGetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::ProtectEventGetResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/protect/event/get";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "event_id" : self.params.event_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Get information about a user event

Get information about a user event including Trust Index score and fraud attributes.

See endpoint docs at <https://plaid.com/docsnone>.*/
    pub fn protect_event_get(
        &self,
        event_id: &str,
    ) -> FluentRequest<'_, ProtectEventGetRequest> {
        FluentRequest {
            client: self,
            params: ProtectEventGetRequest {
                event_id: event_id.to_owned(),
            },
        }
    }
}
