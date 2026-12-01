use serde::{Serialize, Deserialize};
use super::WebhookEnvironmentValues;
///Fired when the attempt to refresh Payroll Income data for a user via `/credit/payroll_income/refresh` failed because the user must re-connect their payroll account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserIncomeVerificationRefreshReconnectNeededWebhook {
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    ///A unique user identifier, created by `/user/create`. Integrations that began using `/user/create` after December 10, 2025 use this field to identify a user instead of the `user_token`. For more details, see [New User APIs](https://plaid.com/docs/api/users/user-apis).
    pub user_id: String,
    ///`USER_INCOME_VERIFICATION_REFRESH_RECONNECT_NEEDED`
    pub webhook_code: String,
    ///`INCOME`
    pub webhook_type: String,
}
impl std::fmt::Display for UserIncomeVerificationRefreshReconnectNeededWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
