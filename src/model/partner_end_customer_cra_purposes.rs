use serde::{Serialize, Deserialize};
use super::PartnerEndCustomerCraUseCases;
///A map of permissible purposes to their corresponding use cases.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PartnerEndCustomerCraPurposes {
    ///The list of use cases associated with a given permissible purpose.
    #[serde(rename = "BUSINESS_NEED_ACCOUNT_REVIEW")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_need_account_review: Option<PartnerEndCustomerCraUseCases>,
    ///The list of use cases associated with a given permissible purpose.
    #[serde(rename = "BUSINESS_NEED_TRANSACTION")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_need_transaction: Option<PartnerEndCustomerCraUseCases>,
    ///The list of use cases associated with a given permissible purpose.
    #[serde(rename = "EMPLOYMENT")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employment: Option<PartnerEndCustomerCraUseCases>,
    ///The list of use cases associated with a given permissible purpose.
    #[serde(rename = "EXTENSION_OF_CREDIT_OR_ACCOUNT_REVIEW")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extension_of_credit_or_account_review: Option<PartnerEndCustomerCraUseCases>,
    ///The list of use cases associated with a given permissible purpose.
    #[serde(rename = "INSURANCE_UNDERWRITING")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub insurance_underwriting: Option<PartnerEndCustomerCraUseCases>,
    ///The list of use cases associated with a given permissible purpose.
    #[serde(rename = "LICENSE_ELIGIBILITY")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license_eligibility: Option<PartnerEndCustomerCraUseCases>,
    ///The list of use cases associated with a given permissible purpose.
    #[serde(rename = "RISK_ASSESSMENT")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk_assessment: Option<PartnerEndCustomerCraUseCases>,
    ///The list of use cases associated with a given permissible purpose.
    #[serde(rename = "WRITTEN_INSTRUCTION")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_instruction: Option<PartnerEndCustomerCraUseCases>,
}
impl std::fmt::Display for PartnerEndCustomerCraPurposes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
