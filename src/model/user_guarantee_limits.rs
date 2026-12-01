use serde::{Serialize, Deserialize};
use super::UserTransferLimitAmount;
///The user's Guaranteed ACH debit limits. Daily, weekly, and monthly limits are configured ceilings, not remaining capacity. Each rolling limit is `null` when no ceiling is enabled for that window.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserGuaranteeLimits {
    ///A transfer limit amount and its currency, or `null` when the limit is not configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_limit: Option<UserTransferLimitAmount>,
    ///A transfer limit amount and its currency, or `null` when the limit is not configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monthly_limit: Option<UserTransferLimitAmount>,
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub transaction_limit: serde_json::Value,
    ///A transfer limit amount and its currency, or `null` when the limit is not configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weekly_limit: Option<UserTransferLimitAmount>,
}
impl std::fmt::Display for UserGuaranteeLimits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
