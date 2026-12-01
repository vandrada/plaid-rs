use serde::{Serialize, Deserialize};
use super::{EwaAttributes, EwaScore};
///BetaEwaReportV1GetResponse defines the response schema for `/beta/ewa_report/v1/get`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BetaEwaReportV1GetResponse {
    ///A set of attributes providing context about the factors that contributed to the EWA scores. Each key is the attribute name and the value is its numeric score, or null if the attribute could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ewa_attributes: Option<EwaAttributes>,
    ///Unique identifier for the generated EWA score group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ewa_report_id: Option<String>,
    ///A list of earned wage access (EWA) scoring entries that map potential advance amounts to repayment likelihood scores. The predefined advance amount ranges are `[0, 25)`, `[25, 50)`, `[50, 100)`, `[100, 200)`, `[200, 300)`, `[300, 400)`, and `[400, 500)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ewa_scores: Option<Vec<EwaScore>>,
    ///The date and time when `ewa_scores` was generated, in ISO 8601 format (e.g. "2018-04-12T03:32:11Z").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation_time: Option<chrono::DateTime<chrono::Utc>>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
}
impl std::fmt::Display for BetaEwaReportV1GetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
