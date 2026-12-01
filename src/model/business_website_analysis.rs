use serde::{Serialize, Deserialize};
use super::{
    BusinessCheckBooleanStatus, BusinessWebsiteBuildStatus, BusinessWebsiteSsl,
    BusinessWhoisRecord,
};
///Website analysis details if a website is found for the provided website in the search terms.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessWebsiteAnalysis {
    ///Tri-state boolean status, where `no_data` indicates the check could not determine a value.
    pub email_is_deliverable: BusinessCheckBooleanStatus,
    ///Tri-state boolean status, where `no_data` indicates the check could not determine a value.
    pub is_parked: BusinessCheckBooleanStatus,
    ///SSL status for the business website.
    pub ssl: BusinessWebsiteSsl,
    ///Build status of the business website. `null` if the build status could not be determined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website_build_status: Option<BusinessWebsiteBuildStatus>,
    ///WHOIS metadata for the business website domain.
    pub whois_record: BusinessWhoisRecord,
}
impl std::fmt::Display for BusinessWebsiteAnalysis {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
