use serde::{Serialize, Deserialize};
use super::YieldRate;
///Details about the fixed income security.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FixedIncome {
    ///The face value that is paid upon maturity of the fixed income security, per unit of security.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_value: Option<f64>,
    ///The issue date for this fixed income security, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue_date: Option<chrono::NaiveDate>,
    ///The maturity date for this fixed income security, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maturity_date: Option<chrono::NaiveDate>,
    ///Details about a fixed income security's expected rate of return.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yield_rate: Option<YieldRate>,
}
impl std::fmt::Display for FixedIncome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
