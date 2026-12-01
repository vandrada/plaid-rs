use serde::{Serialize, Deserialize};
///Report characteristics returned by FICO describing the banking data used to generate the UltraFICO® score.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraPartnerInsightsFicoReportCharacteristics {
    ///Average daily balance over the past 12 months.
    #[serde(rename = "avg_daily_balance_over_12_months")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avg_daily_balance_over12_months: Option<f64>,
    ///Average daily balance over the past 1 month.
    #[serde(rename = "avg_daily_balance_over_1_month")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avg_daily_balance_over1_month: Option<f64>,
    ///Average daily balance over the past 3 months.
    #[serde(rename = "avg_daily_balance_over_3_months")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avg_daily_balance_over3_months: Option<f64>,
    ///Average daily balance over the past 6 months.
    #[serde(rename = "avg_daily_balance_over_6_months")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avg_daily_balance_over6_months: Option<f64>,
    ///Number of days since the earliest transaction in the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_since_earliest_tx: Option<i64>,
    ///Number of days since the most recent insufficient funds fee debit transaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_since_most_recent_insufficient_funds_fee_debit_tx: Option<i64>,
    ///Number of days since the most recent day with a negative ending balance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_since_most_recent_negative_ending_balance: Option<i64>,
    ///Number of days since the most recent transaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_since_most_recent_tx: Option<i64>,
    ///Number of days with at least one transaction over the past 12 months.
    #[serde(rename = "days_with_tx_over_12_months")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_with_tx_over12_months: Option<i64>,
    ///Number of days with at least one transaction over the past 1 month.
    #[serde(rename = "days_with_tx_over_1_month")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_with_tx_over1_month: Option<i64>,
    ///Number of days with at least one transaction over the past 3 months.
    #[serde(rename = "days_with_tx_over_3_months")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_with_tx_over3_months: Option<i64>,
    ///Number of days with at least one transaction over the past 6 months.
    #[serde(rename = "days_with_tx_over_6_months")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_with_tx_over6_months: Option<i64>,
    ///Total number of accounts included in the report. Limited to checking, savings, and money market accounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub num_accounts: Option<i64>,
    ///Number of checking accounts included in the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub num_checking_accounts: Option<i64>,
    ///Number of money market accounts included in the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub num_money_market_accounts: Option<i64>,
    ///Number of savings accounts included in the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub num_savings_accounts: Option<i64>,
    ///Sum of current balances across all accounts in the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_current_balances: Option<f64>,
    ///Total number of days with a negative balance over the past 12 months.
    #[serde(rename = "tot_number_days_with_negative_balance_over_12_months")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_number_days_with_negative_balance_over12_months: Option<i64>,
    ///Total number of days with a negative balance over the past 1 month.
    #[serde(rename = "tot_number_days_with_negative_balance_over_1_month")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_number_days_with_negative_balance_over1_month: Option<i64>,
    ///Total number of days with a negative balance over the past 3 months.
    #[serde(rename = "tot_number_days_with_negative_balance_over_3_months")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_number_days_with_negative_balance_over3_months: Option<i64>,
    ///Total number of days with a negative balance over the past 6 months.
    #[serde(rename = "tot_number_days_with_negative_balance_over_6_months")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_number_days_with_negative_balance_over6_months: Option<i64>,
}
impl std::fmt::Display for CraPartnerInsightsFicoReportCharacteristics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
