use serde::{Serialize, Deserialize};
use super::{FdxEventStatus, FdxPartyType, FdxUpdateReason};
///Details of consent or payment network identifier or other entity's revocation request or other lifecycle status change event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FdxLifecycleEvent {
    ///Identifies the type of a party
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initiator: Option<FdxPartyType>,
    ///Additional information or description of an `OTHER` reason
    #[serde(rename = "otherReason")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_reason: Option<String>,
    ///Reason for lifecycle event status change
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<FdxUpdateReason>,
    ///Current status of indicated entity after reported event change. Not all statuses will be supported on all entity types by all data providers
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<FdxEventStatus>,
    ///ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC3339](https://datatracker.ietf.org/doc/html/rfc3339)
    #[serde(rename = "updatedTime")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_time: Option<chrono::DateTime<chrono::Utc>>,
}
impl std::fmt::Display for FdxLifecycleEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
