use serde::{Serialize, Deserialize};
use super::{BusinessAccount, CashflowReportAccountInsights, Item};
///CashflowReportInsightsGetResponse defines the response schema for `/cashflow_report/insights/get`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashflowReportInsightsGetResponse {
    ///Insights on the account level. These are only returned for Credit and Depository type accounts.
    pub account_insights: CashflowReportAccountInsights,
    ///An array containing the `accounts` associated with the Item for which transactions are being returned. Each transaction can be mapped to its corresponding account via the `account_id` field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<BusinessAccount>,
    ///Metadata about the Item.
    pub item: Item,
    ///Datetime of last Cashflow Report generation in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format ( `YYYY-MM-DDTHH:mm:ssZ` )
    pub last_generated_time: chrono::DateTime<chrono::Utc>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for CashflowReportInsightsGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
