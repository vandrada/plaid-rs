use serde::{Serialize, Deserialize};
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CashAdvancePayFrequency(pub serde_json::Value);
