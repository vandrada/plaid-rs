use serde::{Serialize, Deserialize};
use super::FdxConsentGrant;
///GetConsentsResponse defines the response schema for `/fdx/consents`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GetConsentsResponse {
    ///Consent grants matching the customerId (and optional status) filter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub consent_grants: Vec<FdxConsentGrant>,
}
impl std::fmt::Display for GetConsentsResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
