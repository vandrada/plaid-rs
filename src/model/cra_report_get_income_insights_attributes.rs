use serde::{Serialize, Deserialize};
use super::{CraIncomeInsightsUserSummary, CraReportGetIncomeInsightsStream};
///Income Insights attribute data returned by `/cra/report/get`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetIncomeInsightsAttributes {
    ///The income streams detected for the user.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub income_streams: Vec<CraReportGetIncomeInsightsStream>,
    ///Aggregated summary of all income streams for this user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_summary: Option<CraIncomeInsightsUserSummary>,
}
impl std::fmt::Display for CraReportGetIncomeInsightsAttributes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
