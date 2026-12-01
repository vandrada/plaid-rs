use serde::{Serialize, Deserialize};
///A transaction on the Employment Refresh Report. Note that this transaction differs from a Base Report transaction in that it will only be deposits, and the amounts will be omitted.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraEmploymentRefreshReportTransaction {
    ///The ID of the account in which this transaction occurred.
    pub account_id: String,
    ///For pending transactions, the date that the transaction occurred; for posted transactions, the date that the transaction posted. Both dates are returned in an ISO 8601 format ( `YYYY-MM-DD` ).
    pub date: chrono::NaiveDate,
    ///The string returned by the financial institution to describe the transaction.
    pub original_description: String,
    ///When `true`, identifies the transaction as pending or unsettled. Pending transaction details (name, type, amount, category ID) may change before they are settled.
    pub pending: bool,
    ///The unique ID of the transaction. Like all Plaid identifiers, the `transaction_id` is case sensitive.
    pub transaction_id: String,
}
impl std::fmt::Display for CraEmploymentRefreshReportTransaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
