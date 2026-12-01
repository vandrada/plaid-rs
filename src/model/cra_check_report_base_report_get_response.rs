use serde::{Serialize, Deserialize};
use super::{BaseReport, BaseReportWarning};
///CraCheckReportBaseReportGetResponse defines the response schema for `/cra/check_report/base_report/get`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCheckReportBaseReportGetResponse {
    ///An object representing a Base Report
    pub report: BaseReport,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///This array contains any information about errors or alerts related to the Base Report that did not block generation of the report.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<BaseReportWarning>,
}
impl std::fmt::Display for CraCheckReportBaseReportGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
