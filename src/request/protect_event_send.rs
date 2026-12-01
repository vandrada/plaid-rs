use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::ProtectEvent;
/**You should use this struct via [`PlaidClient::protect_event_send`].

On request success, this will return a [`ProtectEventSendResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectEventSendRequest {
    pub device_session_id: Option<String>,
    pub event: Option<ProtectEvent>,
    pub request_trust_index: Option<bool>,
    pub timestamp: Option<chrono::DateTime<chrono::Utc>>,
}
impl FluentRequest<'_, ProtectEventSendRequest> {
    ///Set the value of the device_session_id field.
    pub fn device_session_id(mut self, device_session_id: &str) -> Self {
        self.params.device_session_id = Some(device_session_id.to_owned());
        self
    }
    ///Set the value of the event field.
    pub fn event(mut self, event: ProtectEvent) -> Self {
        self.params.event = Some(event);
        self
    }
    ///Set the value of the request_trust_index field.
    pub fn request_trust_index(mut self, request_trust_index: bool) -> Self {
        self.params.request_trust_index = Some(request_trust_index);
        self
    }
    ///Set the value of the timestamp field.
    pub fn timestamp(mut self, timestamp: chrono::DateTime<chrono::Utc>) -> Self {
        self.params.timestamp = Some(timestamp);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, ProtectEventSendRequest> {
    type Output = httpclient::InMemoryResult<crate::model::ProtectEventSendResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/protect/event/send";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.device_session_id {
                r = r.json(serde_json::json!({ "device_session_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.event {
                r = r.json(serde_json::json!({ "event" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.request_trust_index {
                r = r.json(serde_json::json!({ "request_trust_index" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.timestamp {
                r = r.json(serde_json::json!({ "timestamp" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Send a new event to enrich user data

Send a new event to enrich user data and optionally get a Trust Index score for the event.

See endpoint docs at <https://plaid.com/docsnone>.*/
    pub fn protect_event_send(&self) -> FluentRequest<'_, ProtectEventSendRequest> {
        FluentRequest {
            client: self,
            params: ProtectEventSendRequest {
                device_session_id: None,
                event: None,
                request_trust_index: None,
                timestamp: None,
            },
        }
    }
}
