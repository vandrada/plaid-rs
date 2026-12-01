use serde::{Serialize, Deserialize};
use super::{
    LinkTokenCreateRequestCraOptionsBaseReport,
    LinkTokenCreateRequestCraOptionsCashflowInsights,
    LinkTokenCreateRequestCraOptionsIncomeInsights,
    LinkTokenCreateRequestCraOptionsLendScore,
    LinkTokenCreateRequestCraOptionsNetworkInsights,
    LinkTokenCreateRequestCraOptionsPartnerInsights,
};
///Specifies options for initializing Link for use with Plaid Check products
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkTokenCreateRequestCraOptions {
    ///Specifies options for initializing Link for use with the Base Report product, specifically the `client_report_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_report: Option<LinkTokenCreateRequestCraOptionsBaseReport>,
    ///Specifies options for initializing Link for use with the Cashflow Insights product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cashflow_insights: Option<LinkTokenCreateRequestCraOptionsCashflowInsights>,
    ///Client-generated identifier, which can be used by lenders to track loan applications.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_report_id: Option<String>,
    ///The number of days of history to include in Plaid Check products. Maximum is 731; minimum is 180. If a value lower than 180 is provided, a minimum of 180 days of history will be requested.
    pub days_requested: i64,
    ///The minimum number of days of data required for the report to be successfully generated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_required: Option<i64>,
    ///Indicates that investment data should be extracted from the linked account(s).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_investments: Option<bool>,
    ///Specifies options for initializing Link for use with the CRA Income Insights product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income_insights: Option<LinkTokenCreateRequestCraOptionsIncomeInsights>,
    ///Specifies options for initializing Link for use with the CRA LendScore product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lend_score: Option<LinkTokenCreateRequestCraOptionsLendScore>,
    ///Specifies options for initializing Link for use with the CRA Network Insights product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network_insights: Option<LinkTokenCreateRequestCraOptionsNetworkInsights>,
    ///Specifies options for initializing Link for use with the Credit Partner Insights product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partner_insights: Option<LinkTokenCreateRequestCraOptionsPartnerInsights>,
}
impl std::fmt::Display for LinkTokenCreateRequestCraOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
