use serde::{Serialize, Deserialize};
use super::PartnerEndCustomerCraPurposes;
///The CRA questionnaire for the end customer.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PartnerEndCustomerCraQuestionnaire {
    ///Denotes whether the technical service provider is involved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_technical_service_provider_involved: Option<bool>,
    ///Denotes whether the third party is involved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_third_party_involved: Option<bool>,
    ///A map of permissible purposes to their corresponding use cases.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purposes: Option<PartnerEndCustomerCraPurposes>,
}
impl std::fmt::Display for PartnerEndCustomerCraQuestionnaire {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
