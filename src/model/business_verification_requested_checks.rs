use serde::{Serialize, Deserialize};
///The optional checks requested for this business verification.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessVerificationRequestedChecks {
    ///Whether industry classification was requested.
    pub include_industry_classification: bool,
    ///Whether website analysis was requested.
    pub include_website_analysis: bool,
}
impl std::fmt::Display for BusinessVerificationRequestedChecks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
