use serde::{Serialize, Deserialize};
/**The outcome of a cash-advance decision.

`APPROVED` - The cash-advance was approved.

`DECLINED` - The cash-advance was declined.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CashAdvanceDecisionOutcome {
    #[serde(rename = "APPROVED")]
    Approved,
    #[serde(rename = "DECLINED")]
    Declined,
}
