use serde::{Serialize, Deserialize};
use super::{
    CraVerificationIncomeItem, CraVerificationIncomeStream,
    CraVerificationIncomeUserSummary,
};
///An object representing an Income Report within the Home Lending Report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVerificationIncomeReport {
    ///The number of days requested by the customer for the Home Lending Income Report.
    pub days_requested: i64,
    ///The time when the Home Lending Income Report was generated.
    pub generated_time: chrono::DateTime<chrono::Utc>,
    ///The list of income streams for this user.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub income_streams: Vec<CraVerificationIncomeStream>,
    ///The list of Items in the report along with the associated metadata about the Item.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<CraVerificationIncomeItem>,
    ///Aggregated summary of all income streams for this user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_summary: Option<CraVerificationIncomeUserSummary>,
}
impl std::fmt::Display for CraVerificationIncomeReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
