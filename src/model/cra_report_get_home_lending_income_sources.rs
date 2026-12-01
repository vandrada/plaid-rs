use serde::{Serialize, Deserialize};
use super::CraBankIncomeIncomeProvider;
///Summary of the income sources backing the Home Lending report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetHomeLendingIncomeSources {
    ///The income providers observed across the user's income streams, ordered by provider name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub income_providers: Vec<CraBankIncomeIncomeProvider>,
    ///The number of income streams detected for the user.
    pub income_stream_count: i64,
}
impl std::fmt::Display for CraReportGetHomeLendingIncomeSources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
