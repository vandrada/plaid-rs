use serde::{Serialize, Deserialize};
use super::{
    AssetReportInvestmentHolding, AssetReportInvestmentSecurity,
    AssetReportInvestmentTransaction,
};
///A set of fields describing the investments data on an account.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssetReportInvestments {
    ///Quantities and values of securities held in the investment account. Map to the `securities` array for security details.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holdings: Vec<AssetReportInvestmentHolding>,
    ///Details of specific securities held in on the investment account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub securities: Vec<AssetReportInvestmentSecurity>,
    ///Transaction history on the investment account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transactions: Vec<AssetReportInvestmentTransaction>,
}
impl std::fmt::Display for AssetReportInvestments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
