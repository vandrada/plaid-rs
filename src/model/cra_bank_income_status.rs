use serde::{Serialize, Deserialize};
/**The status of the income sources.

`ACTIVE`: The income source is active.

`INACTIVE`: The income source is inactive.

`UNKNOWN`: The income source status is unknown.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraBankIncomeStatus {
    #[serde(rename = "ACTIVE")]
    Active,
    #[serde(rename = "INACTIVE")]
    Inactive,
    #[serde(rename = "UNKNOWN")]
    Unknown,
}
