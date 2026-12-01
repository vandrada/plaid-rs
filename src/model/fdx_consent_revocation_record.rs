use serde::{Serialize, Deserialize};
use super::{FdxConsentGrantStatus, FdxPartyType, FdxUpdateReason};
///One revocation record on a consent grant, mirroring the FDX ConsentRevocation entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FdxConsentRevocationRecord {
    ///Identifies the type of a party
    pub initiator: FdxPartyType,
    ///Reason for lifecycle event status change
    pub reason: FdxUpdateReason,
    ///Current status of a consent grant. One of `ACTIVE`, `REVOKED`, `EXPIRED`.
    pub status: FdxConsentGrantStatus,
    ///When the consent grant was revoked
    #[serde(rename = "updatedTime")]
    pub updated_time: chrono::DateTime<chrono::Utc>,
}
impl std::fmt::Display for FdxConsentRevocationRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
