use serde::{Serialize, Deserialize};
use super::CashflowAttributesVersion;
///Specifies options for initializing Link for use with the Cashflow Insights product.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkTokenCreateRequestCraOptionsCashflowInsights {
    ///The version of cashflow attributes. Required if using Cash Flow Insights.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes_version: Option<CashflowAttributesVersion>,
}
impl std::fmt::Display for LinkTokenCreateRequestCraOptionsCashflowInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
