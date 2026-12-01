use serde::{Serialize, Deserialize};
use super::TransferGuaranteeScheduleItem;
///Adaptive guarantee details for a transfer, including the guaranteed amount and settlement schedule. Omitted when no guarantee was attempted.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TransferGuaranteeDetails {
    ///The amount currently covered by Plaid's guarantee (decimal string with two digits of precision e.g. "10.00"). This may change over time as scheduled tranches reach their observation window expiration and become guaranteed.
    pub guaranteed_amount: String,
    ///The adaptive guarantee settlement schedule for this transfer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub schedule: Vec<TransferGuaranteeScheduleItem>,
}
impl std::fmt::Display for TransferGuaranteeDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
