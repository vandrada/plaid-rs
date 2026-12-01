use serde::{Serialize, Deserialize};
use super::{
    BusinessIndustryConfidence, BusinessMerchantCategoryCode,
    BusinessStandardIndustrialClassificationCode,
};
///A predicted NAICS industry classification. Null when classification was not requested or no prediction is available.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IndustryClassification {
    ///NAICS industry code.
    pub code: String,
    /**Confidence in the business's industry classification.
`high`: High confidence in the classification.
`medium`: Moderate confidence in the classification.
`low`: Low confidence in the classification.
`null`: Confidence is unavailable.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<BusinessIndustryConfidence>,
    ///Description of the NAICS industry.
    pub description: String,
    ///Related Merchant Category Codes. Empty when no codes are available.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mcc_codes: Vec<BusinessMerchantCategoryCode>,
    ///Related Standard Industrial Classification codes. Empty when no codes are available.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sic_codes: Vec<BusinessStandardIndustrialClassificationCode>,
}
impl std::fmt::Display for IndustryClassification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
