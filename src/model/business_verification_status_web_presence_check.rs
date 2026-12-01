use serde::{Serialize, Deserialize};
///Status of the digital presence check
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BusinessVerificationStatusWebPresenceCheck {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "not_applicable")]
    NotApplicable,
}
