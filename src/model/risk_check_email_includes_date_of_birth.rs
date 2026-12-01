use serde::{Serialize, Deserialize};
///Indicates whether the email address includes the date of birth or year of birth if known.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum RiskCheckEmailIncludesDateOfBirth {
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "no_data")]
    NoData,
}
