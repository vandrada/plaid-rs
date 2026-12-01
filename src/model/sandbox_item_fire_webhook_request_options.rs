use serde::{Serialize, Deserialize};
///Values to set on the fired webhook's payload. Each field is named after the webhook field it sets. If specified, must not be `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SandboxItemFireWebhookRequestOptions {
    ///The value to send as `new_transactions` in a `TRANSACTIONS` `DEFAULT_UPDATE` webhook. Defaults to 0. Only valid when `webhook_type` is `TRANSACTIONS` and `webhook_code` is `DEFAULT_UPDATE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_transactions: Option<i64>,
}
impl std::fmt::Display for SandboxItemFireWebhookRequestOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
