use serde::{Serialize, Deserialize};
use super::{
    TotalReportInflowAmount, TotalReportInflowAmount30D, TotalReportInflowAmount60D,
    TotalReportInflowAmount90D, TotalReportOutflowAmount, TotalReportOutflowAmount30D,
    TotalReportOutflowAmount60D, TotalReportOutflowAmount90D,
};
///Calculated attributes derived from transaction-level data, aggregated across accounts.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BaseReportUserAttributes {
    ///The number of net NSF fee transactions in the time range for the report (not counting any fees that were reversed within that time range).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsf_overdraft_transactions_count: Option<i64>,
    ///The number of net NSF fee transactions in the last 30 days in the report (not counting any fees that were reversed within that time range).
    #[serde(rename = "nsf_overdraft_transactions_count_30d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsf_overdraft_transactions_count30_d: Option<i64>,
    ///The number of net NSF fee transactions in the last 60 days in the report (not counting any fees that were reversed within that time range).
    #[serde(rename = "nsf_overdraft_transactions_count_60d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsf_overdraft_transactions_count60_d: Option<i64>,
    ///The number of net NSF fee transactions in the last 90 days in the report (not counting any fees that were reversed within that time range).
    #[serde(rename = "nsf_overdraft_transactions_count_90d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsf_overdraft_transactions_count90_d: Option<i64>,
    ///Total amount of money into the report's accounts in the time period of the report. This field only takes into account USD transactions from the accounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_inflow_amount: Option<TotalReportInflowAmount>,
    ///Total amount of money into the report's accounts in the last 30 days. This field only takes into account USD transactions from the accounts.
    #[serde(rename = "total_inflow_amount_30d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_inflow_amount30_d: Option<TotalReportInflowAmount30D>,
    ///Total amount of money into the report's accounts in the last 60 days. This field only takes into account USD transactions from the accounts.
    #[serde(rename = "total_inflow_amount_60d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_inflow_amount60_d: Option<TotalReportInflowAmount60D>,
    ///Total amount of money into the report's accounts in the last 90 days. This field only takes into account USD transactions from the accounts.
    #[serde(rename = "total_inflow_amount_90d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_inflow_amount90_d: Option<TotalReportInflowAmount90D>,
    ///Total amount of money out of the report's accounts in the time period of the report. This field only takes into account USD transactions from the accounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_outflow_amount: Option<TotalReportOutflowAmount>,
    ///Total amount of money out of the report's accounts in the last 30 days. This field only takes into account USD transactions from the accounts.
    #[serde(rename = "total_outflow_amount_30d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_outflow_amount30_d: Option<TotalReportOutflowAmount30D>,
    ///Total amount of money out of the report's accounts in the last 60 days. This field only takes into account USD transactions from the accounts.
    #[serde(rename = "total_outflow_amount_60d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_outflow_amount60_d: Option<TotalReportOutflowAmount60D>,
    ///Total amount of money out of the report's accounts in the last 90 days. This field only takes into account USD transactions from the accounts.
    #[serde(rename = "total_outflow_amount_90d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_outflow_amount90_d: Option<TotalReportOutflowAmount90D>,
}
impl std::fmt::Display for BaseReportUserAttributes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
