use serde::{Serialize, Deserialize};
use super::{WebhookEventDeliveryStatus, WebhookEventPayload};
///A webhook event for your account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookEvent {
    ///Number of delivery attempts Plaid has made for this webhook.
    pub attempt_count: i64,
    /**The current delivery status of the webhook.

`PENDING`: Plaid hasn't recorded a successful delivery and may retry. The webhook may have been delivered even if its status is `PENDING`.

`DELIVERED`: Your endpoint returned a 2xx response.

`FAILED`: Plaid stopped retrying without receiving a 2xx response.*/
    pub delivery_status: WebhookEventDeliveryStatus,
    ///The destination URL Plaid sent the webhook to.
    pub destination_url: String,
    ///The Item ID associated with the webhook, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    ///The time of the most recent delivery attempt. Null if Plaid hasn't attempted delivery yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_attempt_time: Option<chrono::DateTime<chrono::Utc>>,
    ///The most recent HTTP status code returned by the destination, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_http_status_code: Option<i64>,
    ///The JSON body Plaid sent to the webhook destination.
    pub payload: WebhookEventPayload,
    ///The time Plaid sent the webhook.
    pub sent_time: chrono::DateTime<chrono::Utc>,
    ///The webhook code.
    pub webhook_code: String,
    ///The ID of this webhook event. It stays the same across requests, so you can use it to skip events you've already handled. Include it when contacting Support.
    pub webhook_message_id: String,
    ///The webhook type.
    pub webhook_type: String,
}
impl std::fmt::Display for WebhookEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
