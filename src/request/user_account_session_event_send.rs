use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::UserAccountSessionEvent;
/**You should use this struct via [`PlaidClient::user_account_session_event_send`].

On request success, this will return a [`UserAccountSessionEventSendResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAccountSessionEventSendRequest {
    pub cohort_id: Option<String>,
    pub event: UserAccountSessionEvent,
    pub link_session_id: String,
}
impl FluentRequest<'_, UserAccountSessionEventSendRequest> {
    ///Set the value of the cohort_id field.
    pub fn cohort_id(mut self, cohort_id: &str) -> Self {
        self.params.cohort_id = Some(cohort_id.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, UserAccountSessionEventSendRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::UserAccountSessionEventSendResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user_account/session/event/send";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.cohort_id {
                r = r.json(serde_json::json!({ "cohort_id" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "event" : self.params.event }));
            r = r
                .json(
                    serde_json::json!(
                        { "link_session_id" : self.params.link_session_id }
                    ),
                );
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Send User Account Session Event

This endpoint allows sending client-specific events related to Layer sessions for analytics and tracking purposes.

See endpoint docs at <https://plaid.com/docs/api/products/layer/#user_accountsessioneventsend>.*/
    pub fn user_account_session_event_send(
        &self,
        event: UserAccountSessionEvent,
        link_session_id: &str,
    ) -> FluentRequest<'_, UserAccountSessionEventSendRequest> {
        FluentRequest {
            client: self,
            params: UserAccountSessionEventSendRequest {
                cohort_id: None,
                event,
                link_session_id: link_session_id.to_owned(),
            },
        }
    }
}
