use serde::{Serialize, Deserialize};
///CraReportCreateResponse defines the response schema for `/cra/report/create`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportCreateResponse {
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub report_id: serde_json::Value,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for CraReportCreateResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
