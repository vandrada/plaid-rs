use serde::{Serialize, Deserialize};
use super::{CashFlowInsight, MonitoringInsightsStatus, WebhookEnvironmentValues};
///For each item on an enabled user, this webhook will fire up to four times a day with status information. This webhook will not fire immediately upon enrollment in Cash Flow Updates. The payload may contain an `insights` array with insights that have been detected, if any (e.g. `LOW_BALANCE_DETECTED`, `LARGE_DEPOSIT_DETECTED`). Upon receiving the webhook, call `/cra/monitoring_insights/get` to retrieve the updated insights.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashFlowUpdatesInsightsV2Webhook {
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    /**Array containing the insights detected within the generated report, if any. Possible values include:

  `LARGE_DEPOSIT_DETECTED`: signaling a deposit over $5,000

  `LOW_BALANCE_DETECTED`: signaling a balance below $100

  `NEW_LOAN_PAYMENT_DETECTED`: signaling a new loan payment

  `NSF_OVERDRAFT_DETECTED`: signaling an NSF overdraft*/
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub insights: Vec<CashFlowInsight>,
    ///Enum for the status of the insights
    pub status: MonitoringInsightsStatus,
    ///The `user_id` associated with the user whose data is being requested. This is received by calling `/user/create`.
    pub user_id: String,
    ///`CASH_FLOW_INSIGHTS_UPDATED`
    pub webhook_code: String,
    ///`CASH_FLOW_UPDATES`
    pub webhook_type: String,
}
impl std::fmt::Display for CashFlowUpdatesInsightsV2Webhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
