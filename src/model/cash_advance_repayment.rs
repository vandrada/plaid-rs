use serde::{Serialize, Deserialize};
use super::Amount;
///The repayment details for a cash-advance.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CashAdvanceRepayment {
    ///The amount a user is required to pay, including any fees or additional amounts.
    pub amount_due: Amount,
    ///The amount a user paid. Required if there was a payment made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_paid: Option<Amount>,
    ///The date the cash-advance is due, in ISO 8601 format (`YYYY-MM-DD`).
    pub due_date: chrono::NaiveDate,
}
impl std::fmt::Display for CashAdvanceRepayment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
