use serde::{Serialize, Deserialize};
/**The outcome of the image quality check.


`success` - The check passed.

`failed` - The check did not pass.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ImageQualityOutcome {
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "failed")]
    Failed,
}
