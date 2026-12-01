use serde::{Serialize, Deserialize};
/**The outcome of the fraud check.


`success` - The check passed.

`failed` - The check did not pass.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FraudCheckOutcome {
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "failed")]
    Failed,
}
