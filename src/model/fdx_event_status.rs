use serde::{Serialize, Deserialize};
///Current status of indicated entity after reported event change. Not all statuses will be supported on all entity types by all data providers
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FdxEventStatus {
    #[serde(rename = "ACTIVE")]
    Active,
    #[serde(rename = "EXPIRED")]
    Expired,
    #[serde(rename = "REVOKED")]
    Revoked,
    #[serde(rename = "SUSPENDED")]
    Suspended,
}
