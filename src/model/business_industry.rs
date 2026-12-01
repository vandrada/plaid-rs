use serde::{Serialize, Deserialize};
use super::IndustryClassification;
///Industry classifications for the business.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessIndustry {
    ///A predicted NAICS industry classification. Null when classification was not requested or no prediction is available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classification: Option<IndustryClassification>,
}
impl std::fmt::Display for BusinessIndustry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
