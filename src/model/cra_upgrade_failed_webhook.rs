use serde::{Serialize, Deserialize};
use super::WebhookEnvironmentValues;
///Fired when a Check Report upgrade attempt has failed
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraUpgradeFailedWebhook {
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    ///An array of `item_id`s for items that failed to be upgraded by a Check Report upgrade attempt.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub item_ids: Vec<String>,
    ///The `user_id` corresponding to the user the webhook has fired for.
    pub user_id: String,
    ///`UPGRADE_FAILED`
    pub webhook_code: String,
    ///`CHECK_REPORT`
    pub webhook_type: String,
}
impl std::fmt::Display for CraUpgradeFailedWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
