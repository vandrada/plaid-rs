use serde::{Serialize, Deserialize};
use super::{CheckReportWarning, CraLendScoreReport};
///CraCheckReportLendScoreGetResponse defines the response schema for `/cra/check_report/lend_score/get`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCheckReportLendScoreGetResponse {
    ///Contains data for the CRA LendScore Report.
    pub report: CraLendScoreReport,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///If the LendScore generation was successful but a subset of data could not be retrieved, this array will contain information about the errors causing information to be missing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<CheckReportWarning>>,
}
impl std::fmt::Display for CraCheckReportLendScoreGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
