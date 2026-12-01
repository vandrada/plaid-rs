use serde::{Serialize, Deserialize};
///The inquiry type of credit profile report.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraCreditProfileInquiryType {
    #[serde(rename = "SOFT_INQUIRY")]
    SoftInquiry,
    #[serde(rename = "STANDARD_INQUIRY")]
    StandardInquiry,
}
