use serde::{Serialize, Deserialize};
/**The adaptive guarantee outcome for a transfer.

`FULL_INSTANT`: The full transfer amount is guaranteed and funds are available instantly.

`PARTIAL_INSTANT_ONLY`: A partial amount is guaranteed and available instantly; the remainder is not guaranteed.

`PARTIAL_INSTANT_WITH_OBSERVATION_WINDOW`: None of the amount is guaranteed instantly. The full amount becomes guaranteed after an observation window if the transfer has not returned before the window expires.

`NOT_GUARANTEED`: Plaid did not provide a guarantee for this transfer.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum TransferGuaranteeOutcome {
    #[serde(rename = "FULL_INSTANT")]
    FullInstant,
    #[serde(rename = "PARTIAL_INSTANT_ONLY")]
    PartialInstantOnly,
    #[serde(rename = "PARTIAL_INSTANT_WITH_OBSERVATION_WINDOW")]
    PartialInstantWithObservationWindow,
    #[serde(rename = "NOT_GUARANTEED")]
    NotGuaranteed,
}
