use serde::{Serialize, Deserialize};
use super::WebhookEvent;
///BetaWebhookEventsListResponse defines the response schema for `/beta/webhook_events/list`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BetaWebhookEventsListResponse {
    ///Indicates whether another page of webhook events is available.
    pub has_more: bool,
    ///The cursor to send as `cursor` in your next request. Store it even when `has_more` is `false`.
    pub next_cursor: String,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///Webhook events for your account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub webhook_events: Vec<WebhookEvent>,
}
impl std::fmt::Display for BetaWebhookEventsListResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
