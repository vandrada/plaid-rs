use serde::{Serialize, Deserialize};
use super::{TotalReportInflowAmount, TotalReportOutflowAmount};
///Attributes for the VOA report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVoaReportAttributes {
    ///Total amount of money into the report's accounts in the time period of the report. This field only takes into account USD transactions from the accounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_inflow_amount: Option<TotalReportInflowAmount>,
    ///Total amount of money out of the report's accounts in the time period of the report. This field only takes into account USD transactions from the accounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_outflow_amount: Option<TotalReportOutflowAmount>,
}
impl std::fmt::Display for CraVoaReportAttributes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
