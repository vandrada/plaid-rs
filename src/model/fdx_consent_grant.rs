use serde::{Serialize, Deserialize};
use super::{FdxConsentGrantResource, FdxConsentGrantStatus, FdxParty};
///An FDX consent grant.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FdxConsentGrant {
    ///When the consent was initially granted
    #[serde(rename = "createdTime")]
    pub created_time: chrono::DateTime<chrono::Utc>,
    ///When the consent grant will expire. Omitted when the grant has no expiration.
    #[serde(rename = "expirationTime")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiration_time: Option<chrono::DateTime<chrono::Utc>>,
    ///The persistent identifier of the consent grant
    pub id: String,
    ///Non-end-user parties participating in the consent grant (Data Recipient, Data Provider, Data Access Platform).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parties: Vec<FdxParty>,
    ///Permissioned resource entries. Omitted when there are no resources.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resources: Option<Vec<FdxConsentGrantResource>>,
    ///Current status of a consent grant. One of `ACTIVE`, `REVOKED`, `EXPIRED`.
    pub status: FdxConsentGrantStatus,
    ///When the consent grant was last updated
    #[serde(rename = "updatedTime")]
    pub updated_time: chrono::DateTime<chrono::Utc>,
}
impl std::fmt::Display for FdxConsentGrant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
