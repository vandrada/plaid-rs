use serde::{Serialize, Deserialize};
use super::{NumbersAcats, NumbersAton, NumbersRetirement401K};
///Identifying information for transferring holdings to an investment account.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InvestmentsAuthGetNumbers {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acats: Option<Vec<NumbersAcats>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aton: Option<Vec<NumbersAton>>,
    #[serde(rename = "retirement_401k")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retirement401_k: Option<Vec<NumbersRetirement401K>>,
}
impl std::fmt::Display for InvestmentsAuthGetNumbers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
