use serde::{Serialize, Deserialize};
use super::{
    TotalInflowAmount, TotalInflowAmount30D, TotalInflowAmount60D, TotalInflowAmount90D,
    TotalOutflowAmount, TotalOutflowAmount30D, TotalOutflowAmount60D,
    TotalOutflowAmount90D,
};
///Attributes derived from the account's transaction-level data. May be `null` if attributes were not available.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetBaseReportAccountAttributes {
    ///Whether the account is predicted to be the user's primary account, based on an Item-level view of the user's transaction history. At most one account per account type across the user's Items is `true`. `null` if the prediction could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_primary_account: Option<bool>,
    ///The number of net NSF fee transactions on the account in the time range of the report, not counting fees reversed within that time range. Deprecated in `V1` and not supported beginning in `V2`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsf_overdraft_transactions_count: Option<i64>,
    ///The number of net NSF fee transactions on the account in the last 30 days, not counting fees reversed within that time range. Deprecated in `V1` and not supported beginning in `V2`.
    #[serde(rename = "nsf_overdraft_transactions_count_30d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsf_overdraft_transactions_count30_d: Option<i64>,
    ///The number of net NSF fee transactions on the account in the last 60 days, not counting fees reversed within that time range. Deprecated in `V1` and not supported beginning in `V2`.
    #[serde(rename = "nsf_overdraft_transactions_count_60d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsf_overdraft_transactions_count60_d: Option<i64>,
    ///The number of net NSF fee transactions on the account in the last 90 days, not counting fees reversed within that time range. Deprecated in `V1` and not supported beginning in `V2`.
    #[serde(rename = "nsf_overdraft_transactions_count_90d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nsf_overdraft_transactions_count90_d: Option<i64>,
    ///A value from 0 to 1 expressing confidence that the account is the user's primary account; higher is more confident. `null` if the score could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_account_score: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_inflow_amount: Option<TotalInflowAmount>,
    #[serde(rename = "total_inflow_amount_30d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_inflow_amount30_d: Option<TotalInflowAmount30D>,
    #[serde(rename = "total_inflow_amount_60d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_inflow_amount60_d: Option<TotalInflowAmount60D>,
    #[serde(rename = "total_inflow_amount_90d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_inflow_amount90_d: Option<TotalInflowAmount90D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_outflow_amount: Option<TotalOutflowAmount>,
    #[serde(rename = "total_outflow_amount_30d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_outflow_amount30_d: Option<TotalOutflowAmount30D>,
    #[serde(rename = "total_outflow_amount_60d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_outflow_amount60_d: Option<TotalOutflowAmount60D>,
    #[serde(rename = "total_outflow_amount_90d")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_outflow_amount90_d: Option<TotalOutflowAmount90D>,
}
impl std::fmt::Display for CraReportGetBaseReportAccountAttributes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
