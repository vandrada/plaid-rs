use serde::{Serialize, Deserialize};
///Optional checks to run for this verification. Omit or set to null to run Business Search only.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessVerificationCreateRequestOptions {
    ///Whether to run industry classification. Defaults to `false` when omitted or `null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_industry_classification: Option<bool>,
    ///Whether to run website analysis. Defaults to `false` when omitted or `null`. When `true`, `business.website` is required.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_website_analysis: Option<bool>,
}
impl std::fmt::Display for BusinessVerificationCreateRequestOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
