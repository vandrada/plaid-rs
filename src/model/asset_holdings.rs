use serde::{Serialize, Deserialize};
use super::AssetHolding;
///Documentation not found in the MISMO model viewer and not provided by Freddie Mac.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssetHoldings {
    ///The holdings associated with the account. In CRA reports, this array may be empty when recent investment data was unavailable at report generation.
    #[serde(rename = "ASSET_HOLDING")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asset_holding: Vec<AssetHolding>,
}
impl std::fmt::Display for AssetHoldings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
