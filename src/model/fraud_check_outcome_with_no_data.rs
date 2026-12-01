use serde::{Serialize, Deserialize};
/**The outcome of the fraud check.


`success` - The check passed.

`failed` - The check did not pass.

`no_data` - The check could not be performed due to insufficient data.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FraudCheckOutcomeWithNoData {
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "no_data")]
    NoData,
}
