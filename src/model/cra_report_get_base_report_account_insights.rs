use serde::{Serialize, Deserialize};
use super::{
    BaseReportAverageFlowInsights, BaseReportNumberFlowInsights,
    CraReportGetBaseReportLongestGapInsight,
};
///Insights derived from the account's transaction-level data. Omitted if insights were not available.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetBaseReportAccountInsights {
    ///The average number of days between sequential transactions. `null` if it could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub average_days_between_transactions: Option<f64>,
    ///The average amount of transactions that moved money into the account in each calendar month. Only USD transactions are counted. Empty for non-depository accounts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub average_inflow_amounts: Vec<BaseReportAverageFlowInsights>,
    ///The average amount of transactions that moved money out of the account in each calendar month. Only USD transactions are counted. Empty for non-depository accounts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub average_outflow_amounts: Vec<BaseReportAverageFlowInsights>,
    ///The longest gap between sequential transactions in each calendar month.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub longest_gaps_between_transactions: Vec<CraReportGetBaseReportLongestGapInsight>,
    ///The date of the most recent transaction on the account. `null` if the account has no transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most_recent_transaction_date: Option<chrono::NaiveDate>,
    ///The number of days with no transactions.
    pub number_of_days_no_transactions: i64,
    ///The number of transactions that moved money into the account in each calendar month. Empty for non-depository accounts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub number_of_inflows: Vec<BaseReportNumberFlowInsights>,
    ///The number of transactions that moved money out of the account in each calendar month. Empty for non-depository accounts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub number_of_outflows: Vec<BaseReportNumberFlowInsights>,
    ///The date of the earliest transaction on the account. `null` if the account has no transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest_transaction_date: Option<chrono::NaiveDate>,
}
impl std::fmt::Display for CraReportGetBaseReportAccountInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
