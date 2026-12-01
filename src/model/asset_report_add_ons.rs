use serde::{Serialize, Deserialize};
/**Add-ons that should be included in the Asset Report.

`investments`: The Investments add-on

`fast_assets`: The Fast Assets add-on*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum AssetReportAddOns {
    #[serde(rename = "investments")]
    Investments,
    #[serde(rename = "fast_assets")]
    FastAssets,
}
