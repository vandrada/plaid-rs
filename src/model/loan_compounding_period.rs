use serde::{Serialize, Deserialize};
///The frequency at which interest is compounded.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum LoanCompoundingPeriod {
    #[serde(rename = "daily")]
    Daily,
    #[serde(rename = "weekly")]
    Weekly,
    #[serde(rename = "biweekly")]
    Biweekly,
    #[serde(rename = "semimonthly")]
    Semimonthly,
    #[serde(rename = "monthly")]
    Monthly,
    #[serde(rename = "semiannually")]
    Semiannually,
    #[serde(rename = "annually")]
    Annually,
}
