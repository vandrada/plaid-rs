use serde::{Serialize, Deserialize};
use super::CraIncomeMetrics;
///Aggregated summary of all income streams for this user.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraIncomeInsightsUserSummary {
    ///List of a user's aggregated income metrics for each currency.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub income_metrics: Vec<CraIncomeMetrics>,
}
impl std::fmt::Display for CraIncomeInsightsUserSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
