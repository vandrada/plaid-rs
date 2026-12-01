use serde::{Serialize, Deserialize};
use super::CraVerificationIncomeMetrics;
///Aggregated summary of all income streams for this user.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVerificationIncomeUserSummary {
    ///List of a user's aggregated income metrics for each currency.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub income_metrics: Vec<CraVerificationIncomeMetrics>,
}
impl std::fmt::Display for CraVerificationIncomeUserSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
