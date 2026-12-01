use serde::{Serialize, Deserialize};
///Current status of a consent grant. One of `ACTIVE`, `REVOKED`, `EXPIRED`.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FdxConsentGrantStatus {
    #[serde(rename = "ACTIVE")]
    Active,
    #[serde(rename = "REVOKED")]
    Revoked,
    #[serde(rename = "EXPIRED")]
    Expired,
}
