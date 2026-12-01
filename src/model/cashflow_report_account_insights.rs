use serde::{Serialize, Deserialize};
use super::{CashflowReportHistoricalBalance, CashflowReportMonthlySummary};
///Insights on the account level. These are only returned for Credit and Depository type accounts.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CashflowReportAccountInsights {
    /**Calculated data about the historical balances on the account.

Available for `credit` and `depository` type accounts.*/
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub historical_balances: Vec<CashflowReportHistoricalBalance>,
    ///Monthly summary statistics derived from transaction-level data.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub monthly_summaries: Vec<CashflowReportMonthlySummary>,
}
impl std::fmt::Display for CashflowReportAccountInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
