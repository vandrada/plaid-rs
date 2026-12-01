use serde::{Serialize, Deserialize};
///Status of the business identity verification check
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BusinessVerificationStatusBusinessVerificationCheck {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "failed")]
    Failed,
}
