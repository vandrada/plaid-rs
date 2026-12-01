use serde::{Serialize, Deserialize};
use super::FdxConsentRevocationRecord;
///The revocation history of a consent grant. Response body for GET /fdx/consents/{consentId}/revocation.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FdxConsentRevocations {
    ///Revocation records for the consent grant, most recent first. Empty when the grant has never been revoked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revocations: Vec<FdxConsentRevocationRecord>,
}
impl std::fmt::Display for FdxConsentRevocations {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
