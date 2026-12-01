use serde::{Serialize, Deserialize};
use super::HoldingTaxLotPositionType;
///A single acquisition lot within a holding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoldingTaxLot {
    ///The total cost basis of this lot, inclusive of any fees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_basis: Option<f64>,
    ///The current market value of this lot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_value: Option<f64>,
    ///The financial institution's identifier for this lot. Null if the institution does not provide a lot identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub institution_lot_id: Option<String>,
    ///The date and time this lot was acquired, in ISO 8601 format. Null if the institution does not provide acquisition datetime data. When the institution only provides a date, the time defaults to `T00:00:00Z`; this does not mean the lot was acquired at midnight UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_purchase_datetime: Option<chrono::DateTime<chrono::Utc>>,
    ///Indicates whether a holding lot position is long or short. Possible values are `LONG` and `SHORT`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_type: Option<HoldingTaxLotPositionType>,
    ///The price per unit of the security at the time this lot was acquired.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase_price: Option<f64>,
    ///The number of units of the security in this lot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
}
impl std::fmt::Display for HoldingTaxLot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
