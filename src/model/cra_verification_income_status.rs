use serde::{Serialize, Deserialize};
/**The status of the income source.

`ACTIVE`: The income source is active.

`INACTIVE`: The income source is inactive.

`UNKNOWN`: The income source status is unknown.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraVerificationIncomeStatus {
    #[serde(rename = "ACTIVE")]
    Active,
    #[serde(rename = "INACTIVE")]
    Inactive,
    #[serde(rename = "UNKNOWN")]
    Unknown,
}
