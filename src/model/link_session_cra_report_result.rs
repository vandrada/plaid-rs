use serde::{Serialize, Deserialize};
///Plaid Check report details for the Link session.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinkSessionCraReportResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_id: Option<serde_json::Value>,
}
impl std::fmt::Display for LinkSessionCraReportResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
