use serde::{Serialize, Deserialize};
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessIndustryConfidence(pub serde_json::Value);
