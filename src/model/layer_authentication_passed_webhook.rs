use serde::{Serialize, Deserialize};
use super::WebhookEnvironmentValues;
///Indicates that Plaid's authentication process has completed for a user and that Plaid has verified that the user owns their phone number. If you receive this webhook, you should skip your own OTP phone number verification flow for the user, even if the user does not complete the entire Link flow. If the user doesn't complete the full Link flow (as verified by your being able to successfully call `/user_account/session/get` using the `public_token` from the `onSuccess` callback) it is recommended that you implement [webhook verification](https://plaid.com/docs/api/webhooks/webhook-verification/) or another technique to avoid webhook spoofing attacks.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerAuthenticationPassedWebhook {
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    ///An identifier for the Link session these events occurred in
    pub link_session_id: String,
    ///The Link token used to create the Link session these events are from
    pub link_token: String,
    ///`LAYER_AUTHENTICATION_PASSED`
    pub webhook_code: String,
    ///`LAYER`
    pub webhook_type: String,
}
impl std::fmt::Display for LayerAuthenticationPassedWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
