use serde::{Serialize, Deserialize};
use super::{MonitoringInsightsStatus, WebhookEnvironmentValues};
///For each user's Item enabled for Cash Flow Updates, this webhook will fire when an update detects a balance below $100. Upon receiving the webhook, call `/cra/monitoring_insights/get` to retrieve the updated insights.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashFlowUpdatesLowBalanceWebhook {
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    ///Enum for the status of the insights
    pub status: MonitoringInsightsStatus,
    ///The `user_id` that the report is associated with
    pub user_id: String,
    ///`LOW_BALANCE_DETECTED`
    pub webhook_code: String,
    ///`CASH_FLOW_UPDATES`
    pub webhook_type: String,
}
impl std::fmt::Display for CashFlowUpdatesLowBalanceWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
