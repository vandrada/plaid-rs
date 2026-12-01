use serde::{Serialize, Deserialize};
///Status of the business risk assessment check
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BusinessVerificationStatusRiskCheck {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "failed")]
    Failed,
}
