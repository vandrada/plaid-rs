use serde::{Serialize, Deserialize};
use super::{AuthorizationGuaranteeScheduleItem, TransferGuaranteeOutcome};
///Adaptive guarantee details for a transfer authorization, including the guarantee outcome and settlement schedule. Omitted when no guarantee was attempted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationGuaranteeDetails {
    /**The adaptive guarantee outcome for a transfer.

`FULL_INSTANT`: The full transfer amount is guaranteed and funds are available instantly.

`PARTIAL_INSTANT_ONLY`: A partial amount is guaranteed and available instantly; the remainder is not guaranteed.

`PARTIAL_INSTANT_WITH_OBSERVATION_WINDOW`: None of the amount is guaranteed instantly. The full amount becomes guaranteed after an observation window if the transfer has not returned before the window expires.

`NOT_GUARANTEED`: Plaid did not provide a guarantee for this transfer.*/
    pub outcome: TransferGuaranteeOutcome,
    ///The adaptive guarantee settlement schedule for this authorization.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub schedule: Vec<AuthorizationGuaranteeScheduleItem>,
}
impl std::fmt::Display for AuthorizationGuaranteeDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
