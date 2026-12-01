use serde::{Serialize, Deserialize};
///The type of interest rate.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum LiabilityOverrideInterestRateType {
    #[serde(rename = "fixed")]
    Fixed,
    #[serde(rename = "variable")]
    Variable,
}
