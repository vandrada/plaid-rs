use serde::{Serialize, Deserialize};
///Object containing information on account fee transactions for the 401k account.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InvestmentsAuth401KFeeDetails {
    ///Sum of account fee transactions on this account, for the past 12 months.
    #[serde(rename = "account_fee_amount_12m")]
    pub account_fee_amount12_m: f64,
    ///Number of account fee transactions on this account, for the past 12 months.
    #[serde(rename = "account_fee_count_12m")]
    pub account_fee_count12_m: i64,
}
impl std::fmt::Display for InvestmentsAuth401KFeeDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
