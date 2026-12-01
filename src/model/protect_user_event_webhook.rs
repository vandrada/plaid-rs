use serde::{Serialize, Deserialize};
use super::WebhookEnvironmentValues;
///Fired when there has been a new user event. The webhook payload contains limited information about the event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectUserEventWebhook {
    ///The `client_user_id` provided by the client when the user was created via `/user/create` or Link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_user_id: Option<String>,
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    ///The event ID of the user event that occurred.
    pub event_id: String,
    ///The type of user event that occurred. Possible values include `LINK_COMPLETE` (the Link session has finished and a Trust Index score has been computed without waiting for transaction extraction) and `PROTECT_RUN_FINISH` (extraction-required scoring is complete, including transaction extraction; may arrive 30 seconds or more after Link completion).
    pub event_type: String,
    ///An identifier for the Link session this event occurred in
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_session_id: Option<String>,
    ///The timestamp of the event, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format, e.g. `"2017-09-14T14:42:19.350Z"`
    pub timestamp: chrono::DateTime<chrono::Utc>,
    ///The Plaid User ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    ///`PROTECT_USER_EVENT`
    pub webhook_code: String,
    ///`"PROTECT"`
    pub webhook_type: String,
}
impl std::fmt::Display for ProtectUserEventWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
