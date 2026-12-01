use serde::{Serialize, Deserialize};
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessRegistrationStatus(pub serde_json::Value);
