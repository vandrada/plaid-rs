use serde::{Serialize, Deserialize};
use super::BaseReportTransaction;
///Transaction data associated with the account.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVoaReportTransactionsInsights {
    ///Transaction history associated with the account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub all_transactions: Vec<BaseReportTransaction>,
    ///The latest timeframe provided by the FI, in an ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::NaiveDate>,
    ///The earliest timeframe provided by the FI, in an ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::NaiveDate>,
}
impl std::fmt::Display for CraVoaReportTransactionsInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
