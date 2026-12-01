use serde::{Serialize, Deserialize};
use super::{
    BaseReportAverageFlowInsights, BaseReportLongestGapInsights,
    BaseReportNumberFlowInsights,
};
///Calculated insights derived from transaction-level data. This field has been deprecated in favor of [Base Report attributes aggregated across accounts](https://plaid.com/docs/api/products/check-legacy/#cra-check_report-base_report-get-response-report-attributes) and will be removed in a future release.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BaseReportAccountInsights {
    ///Average number of days between sequential transactions
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub average_days_between_transactions: Option<f64>,
    ///Average amount of transactions that moved money into the account in a time period. This array will be empty for non-depository accounts. This field only takes into account USD transactions from the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub average_inflow_amounts: Option<Vec<BaseReportAverageFlowInsights>>,
    ///Average amount of transactions out of the account in a time period. This array will be empty for non-depository accounts. This field only takes into account USD transactions from the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub average_outflow_amounts: Option<Vec<BaseReportAverageFlowInsights>>,
    ///Number of days available for the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_available: Option<i64>,
    ///Longest gap between sequential transactions in a time period. This array can include multiple time periods.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longest_gaps_between_transactions: Option<Vec<BaseReportLongestGapInsights>>,
    ///Date of the most recent transaction for the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most_recent_transaction_date: Option<chrono::NaiveDate>,
    ///Number of days with no transactions
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_of_days_no_transactions: Option<i64>,
    ///The number of transactions that moved money into the account. This array will be empty for non-depository accounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_of_inflows: Option<Vec<BaseReportNumberFlowInsights>>,
    ///The number of outflows from the account. This array will be empty for non-depository accounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_of_outflows: Option<Vec<BaseReportNumberFlowInsights>>,
    ///Date of the earliest transaction for the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest_transaction_date: Option<chrono::NaiveDate>,
}
impl std::fmt::Display for BaseReportAccountInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
