use serde::{Serialize, Deserialize};
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportCreatePrismCashScoreVersion(pub serde_json::Value);
