use serde::{Serialize, Deserialize};
use super::{
    BusinessDigitalPresenceCheck, BusinessRiskCheck, BusinessSearchTerms,
    BusinessVerificationCheck, BusinessVerificationRequestedChecks,
    BusinessVerificationStatusOverall,
};
///A business verification represents a check of a business's identity and risk profile, including information collected about the business and results from third-party data providers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessVerificationCreateResponse {
    ///Results from the business identity verification check, which matches the submitted business information against data provider records. `officers` is one result for all submitted officers, as reported by the data provider. `registered_agent` compares the submitted officer names against the business's registered agent. Both are `no_input` when no officers were submitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_verification: Option<BusinessVerificationCheck>,
    ///A unique ID that identifies the end user in your system. Either a `user_id` or the `client_user_id` must be provided. This ID can also be used to associate user-specific data from other Plaid products. Financial Account Matching requires this field and the `/link/token/create` `client_user_id` to be consistent. Personally identifiable information, such as an email address or phone number, should not be used in the `client_user_id`.
    pub client_user_id: String,
    ///An ISO8601 formatted timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    ///An ISO8601 formatted timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
    ///Results from the digital presence check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digital_presence_check: Option<BusinessDigitalPresenceCheck>,
    ///ID of the associated business verification.
    pub id: String,
    ///An ISO8601 formatted timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redacted_at: Option<chrono::DateTime<chrono::Utc>>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///The optional checks requested for this business verification.
    pub requested_checks: BusinessVerificationRequestedChecks,
    ///Results from the business risk assessment check
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk_check: Option<BusinessRiskCheck>,
    ///The business information that was used to perform the verification search
    pub search_terms: BusinessSearchTerms,
    ///A shareable URL that can be sent directly to the user to complete verification
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shareable_url: Option<String>,
    ///Status of the overall business verification
    pub status: BusinessVerificationStatusOverall,
}
impl std::fmt::Display for BusinessVerificationCreateResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
