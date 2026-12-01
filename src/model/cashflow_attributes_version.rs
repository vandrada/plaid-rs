use serde::{Serialize, Deserialize};
///The version of cashflow attributes. Required if using Cash Flow Insights.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CashflowAttributesVersion {
    #[serde(rename = "v1.0")]
    V10,
    #[serde(rename = "v2.0")]
    V20,
    #[serde(rename = "CFI1")]
    Cfi1,
}
