use serde::{Serialize, Deserialize};
use super::GseReportType;
///Specifies options for creating reports that can be shared with GSEs for mortgage verification.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCheckReportGseOptions {
    ///Specifies which types of reports should be made available to GSEs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub report_types: Vec<GseReportType>,
}
impl std::fmt::Display for CraCheckReportGseOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
