use serde::{Serialize, Deserialize};
use super::WebhookEnvironmentValues;
///Fired when the user changes the consent duration at their institution, and the change updates the Item's `consent_expiration_time`. The payload carries the new `consent_expiration_time` value. The `consent_expiration_time` can still be sourced from `/item/get`. `PENDING_DISCONNECT` will still be fired 7 days before the Item is scheduled to disconnect. This webhook is in beta. Currently, it is fired only for Chase items.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsentUpdatedWebhook {
    ///The date and time at which the Item's access consent will expire, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format. `null` if the Item's consent no longer expires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent_expiration_time: Option<chrono::DateTime<chrono::Utc>>,
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    ///The `item_id` of the Item associated with this webhook, warning, or error
    pub item_id: String,
    ///The Plaid `user_id` of the User associated with this webhook, warning, or error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    ///`CONSENT_UPDATED`
    pub webhook_code: String,
    ///`ITEM`
    pub webhook_type: String,
}
impl std::fmt::Display for ConsentUpdatedWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
