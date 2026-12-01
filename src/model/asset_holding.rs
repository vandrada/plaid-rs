use serde::{Serialize, Deserialize};
///Documentation not found in the MISMO model viewer and not provided by Freddie Mac.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssetHolding {
    ///current price of investment holding
    #[serde(rename = "AssetHoldingCurrentPriceAmount")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_current_price_amount: Option<f64>,
    ///Description of holding
    #[serde(rename = "AssetHoldingDescription")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_description: Option<String>,
    ///Unique id of investment position
    #[serde(rename = "AssetHoldingID")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_id: Option<String>,
    ///market value of investment position
    #[serde(rename = "AssetHoldingMarketValueAmount")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_market_value_amount: Option<f64>,
    ///Whether or not the stock is restricted, i.e. "Restricted" or "Not Restricted"
    #[serde(rename = "AssetHoldingRestrictedIndicator")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_restricted_indicator: Option<String>,
    ///Security name of investment holding
    #[serde(rename = "AssetHoldingSecurityName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_security_name: Option<String>,
    ///Investment position's market ticker symbol
    #[serde(rename = "AssetHoldingSymbol")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_symbol: Option<String>,
    ///Type of holding (e.g. bond, stock, crypto, other)
    #[serde(rename = "AssetHoldingType")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_type: Option<String>,
    ///Number of units of holding
    #[serde(rename = "AssetHoldingUnits")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_units: Option<f64>,
    ///Amount of holding vested
    #[serde(rename = "AssetHoldingVestedAmount")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_vested_amount: Option<f64>,
    ///US Dollar
    #[serde(rename = "Currency")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}
impl std::fmt::Display for AssetHolding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
