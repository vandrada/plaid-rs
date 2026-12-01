use serde::{Serialize, Deserialize};
use super::{
    BusinessFieldMatchSummary, BusinessVerificationStatusWebPresenceCheck,
    BusinessWebsiteAnalysis,
};
///Results from the digital presence check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessDigitalPresenceCheck {
    ///Summary of how a specific business field matched against data provider results
    pub address: BusinessFieldMatchSummary,
    ///Summary of how a specific business field matched against data provider results
    pub email_address: BusinessFieldMatchSummary,
    ///Summary of how a specific business field matched against data provider results
    pub phone_number: BusinessFieldMatchSummary,
    ///A score from 0 to 100 indicating digital presence confidence. `null` if no digital presence score is available for this verification. A completed check can have `status: failed` and a `null` score when website analysis could not produce a score; this does not represent a score of zero. Read `status` separately to determine the check outcome; `null` does not mean the check is still running. When website analysis was not requested, the entire `digital_presence_check` object is `null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<i64>,
    ///Status of the digital presence check
    pub status: BusinessVerificationStatusWebPresenceCheck,
    ///Summary of how a specific business field matched against data provider results
    pub website: BusinessFieldMatchSummary,
    ///Website analysis details if a website is found for the provided website in the search terms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website_analysis: Option<BusinessWebsiteAnalysis>,
}
impl std::fmt::Display for BusinessDigitalPresenceCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
