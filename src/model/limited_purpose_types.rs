use serde::{Serialize, Deserialize};
use super::LimitedPurposeType;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LimitedPurposeTypes(pub Vec<LimitedPurposeType>);
