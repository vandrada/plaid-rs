use serde::{Serialize, Deserialize};
///A CRA use case under a permissible purpose.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum PartnerEndCustomerCraUseCase {
    #[serde(rename = "CREDIT_UNDERWRITING")]
    CreditUnderwriting,
    #[serde(rename = "TENANT_SCREENING")]
    TenantScreening,
    #[serde(rename = "INVESTOR_OR_SERVICER_OF_CREDIT")]
    InvestorOrServicerOfCredit,
    #[serde(rename = "UTILITIES")]
    Utilities,
    #[serde(rename = "BANK_ACCOUNT_OPENING")]
    BankAccountOpening,
    #[serde(rename = "IDENTITY_VERIFICATION_FRAUD_PREVENTION")]
    IdentityVerificationFraudPrevention,
    #[serde(rename = "COLLECTIONS_DEBT_RECOVERY")]
    CollectionsDebtRecovery,
}
