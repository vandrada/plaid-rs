use serde::{Serialize, Deserialize};
use super::Amount;
///The details of a cash-advance associated with the decision. Required when `is_taken` is `true`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CashAdvanceInfo {
    ///The amount a user was approved for in a cash-advance.
    pub amount_approved: Amount,
    ///The amount a user is required to pay, including any fees or additional amounts. Required when `cash_advance` is provided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_due: Option<Amount>,
    ///The date the cash-advance is due, in ISO 8601 format (`YYYY-MM-DD`). Required when `cash_advance` is provided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<chrono::NaiveDate>,
}
impl std::fmt::Display for CashAdvanceInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
