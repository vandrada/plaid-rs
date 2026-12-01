use serde::{Serialize, Deserialize};
use super::{MonitoringInsightsStatus, WebhookEnvironmentValues};
///For each user's Item enabled for Cash Flow Updates, this webhook will fire between one and four times a day with information on the status of the update. This webhook will not fire immediately upon enrollment in Cash Flow Updates. Upon receiving the webhook, call `/cra/monitoring_insights/get` to retrieve the updated insights. At approximately the same time as the `INSIGHTS_UPDATED` webhook, any event-driven `CASH_FLOW_UPDATES` webhooks (e.g. `LOW_BALANCE_DETECTED`, `LARGE_DEPOSIT_DETECTED`) that were triggered by the update will also fire. This webhook has been replaced by the `CASH_FLOW_INSIGHTS_UPDATED` webhook for all customers who began using Plaid Check on or after December 10, 2025.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashFlowUpdatesInsightsWebhook {
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    ///Enum for the status of the insights
    pub status: MonitoringInsightsStatus,
    ///The `user_id` that the report is associated with
    pub user_id: String,
    ///`INSIGHTS_UPDATED`
    pub webhook_code: String,
    ///`CASH_FLOW_UPDATES`
    pub webhook_type: String,
}
impl std::fmt::Display for CashFlowUpdatesInsightsWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
