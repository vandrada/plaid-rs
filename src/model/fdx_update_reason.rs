use serde::{Serialize, Deserialize};
///Reason for lifecycle event status change
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FdxUpdateReason {
    #[serde(rename = "BUSINESS_RULE")]
    BusinessRule,
    #[serde(rename = "SECURITY_EVENT")]
    SecurityEvent,
    #[serde(rename = "USER_ACTION")]
    UserAction,
    #[serde(rename = "OTHER")]
    Other,
}
