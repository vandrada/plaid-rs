use serde::{Serialize, Deserialize};
///Status of the overall business verification
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BusinessVerificationStatusOverall {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "failed")]
    Failed,
}
