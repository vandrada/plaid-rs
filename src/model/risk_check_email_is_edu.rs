use serde::{Serialize, Deserialize};
///Indicates whether the email address domain is an educational institution domain if known.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum RiskCheckEmailIsEdu {
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "no_data")]
    NoData,
}
