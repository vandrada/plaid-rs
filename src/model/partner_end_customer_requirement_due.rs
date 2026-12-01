use serde::{Serialize, Deserialize};
///A field that may be required to be submitted for enablement.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum PartnerEndCustomerRequirementDue {
    #[serde(rename = "legal_entity_name")]
    LegalEntityName,
    #[serde(rename = "website")]
    Website,
    #[serde(rename = "application_name")]
    ApplicationName,
    #[serde(rename = "is_diligence_attested")]
    IsDiligenceAttested,
    #[serde(rename = "technical_contact")]
    TechnicalContact,
    #[serde(rename = "billing_contact")]
    BillingContact,
    #[serde(rename = "address")]
    Address,
    #[serde(rename = "bank_addendum_acceptance")]
    BankAddendumAcceptance,
    #[serde(rename = "questionnaires.cra")]
    QuestionnairesCra,
}
