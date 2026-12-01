use serde::{Serialize, Deserialize};
use super::WebhookEnvironmentValues;
///Fired when the status of an onboarding originator has been updated. Call `/transfer/originator/get` to check the latest status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferPlatformOnboardingUpdateWebhook {
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    ///The client ID of the originator
    pub originator_client_id: String,
    ///`"PLATFORM_ONBOARDING_UPDATE"`
    pub webhook_code: String,
    ///`"TRANSFER"`
    pub webhook_type: String,
}
impl std::fmt::Display for TransferPlatformOnboardingUpdateWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
