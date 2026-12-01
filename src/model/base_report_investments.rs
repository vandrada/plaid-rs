use serde::{Serialize, Deserialize};
use super::{
    BaseReportInvestmentHolding, BaseReportInvestmentSecurity,
    BaseReportInvestmentTransaction,
};
///A set of fields describing the investments data on an account. Its arrays may be empty.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BaseReportInvestments {
    ///Quantities and values of securities held in the investment account. Map to the `securities` array for security details.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holdings: Vec<BaseReportInvestmentHolding>,
    ///Transaction history on the investment account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub investment_transactions: Vec<BaseReportInvestmentTransaction>,
    ///Details of specific securities held in the investment account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub securities: Vec<BaseReportInvestmentSecurity>,
}
impl std::fmt::Display for BaseReportInvestments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
