use serde::{Serialize, Deserialize};
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportCreatePrismExtendVersion(pub serde_json::Value);
