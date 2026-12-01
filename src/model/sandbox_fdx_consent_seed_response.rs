use serde::{Serialize, Deserialize};
///Response containing the identifier of the seeded FDX consent grant, which can then be listed, retrieved, and revoked through the FDX Consent API.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SandboxFdxConsentSeedResponse {
    ///The identifier of the newly seeded FDX consent grant.
    pub consent_id: String,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for SandboxFdxConsentSeedResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
