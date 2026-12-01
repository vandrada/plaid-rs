use serde::{Serialize, Deserialize};
use super::InvestmentTransaction;
///Object containing information on contribution transactions for the 401k account. Note that the sum fields in this object represent the total of absolute contribution values.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InvestmentsAuth401KContributionDetails {
    ///Sum of the contribution transactions on this account, for the past 12 months.
    #[serde(rename = "contribution_amount_12m")]
    pub contribution_amount12_m: f64,
    ///Sum of the contribution transactions on this account, for the past month.
    #[serde(rename = "contribution_amount_1m")]
    pub contribution_amount1_m: f64,
    ///Sum of the contribution transactions on this account, for the past 6 months.
    #[serde(rename = "contribution_amount_6m")]
    pub contribution_amount6_m: f64,
    ///Number of contribution transactions on this account, for the past 12 months.
    #[serde(rename = "contribution_count_12m")]
    pub contribution_count12_m: i64,
    ///Number of contribution transactions on this account, for the past month.
    #[serde(rename = "contribution_count_1m")]
    pub contribution_count1_m: i64,
    ///Number of contribution transactions on this account, for the past 6 months.
    #[serde(rename = "contribution_count_6m")]
    pub contribution_count6_m: i64,
    ///A list of the most recent contribution transactions for the 401k account. Includes all contributions made on the same day.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last_contribution_transactions: Vec<InvestmentTransaction>,
}
impl std::fmt::Display for InvestmentsAuth401KContributionDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
