use serde::{Serialize, Deserialize};
use super::CashflowAttributesSchema;
///Contains data for the CRA Cashflow Insights Report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCashflowInsightsReport {
    ///A map of cash flow attributes, where the key is a string, and the value is a string, float, int, or boolean. The specific list of attributes will depend on the cash flow attributes version used. For a full list of all ~2,000 attributes, contact your account manager.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<CashflowAttributesSchema>,
    ///The time when the report was generated.
    pub generated_time: chrono::DateTime<chrono::Utc>,
    ///The unique identifier associated with the report object.
    pub report_id: String,
}
impl std::fmt::Display for CraCashflowInsightsReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
