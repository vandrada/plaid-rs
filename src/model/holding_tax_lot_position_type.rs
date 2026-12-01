use serde::{Serialize, Deserialize};
///Indicates whether a holding lot position is long or short. Possible values are `LONG` and `SHORT`.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum HoldingTaxLotPositionType {
    #[serde(rename = "LONG")]
    Long,
    #[serde(rename = "SHORT")]
    Short,
}
