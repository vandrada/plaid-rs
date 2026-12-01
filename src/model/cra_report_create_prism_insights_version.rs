use serde::{Serialize, Deserialize};
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportCreatePrismInsightsVersion(pub serde_json::Value);
