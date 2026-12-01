use serde::{Serialize, Deserialize};
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportCreatePrismDetectVersion(pub serde_json::Value);
