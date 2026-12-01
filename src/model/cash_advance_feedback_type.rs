use serde::{Serialize, Deserialize};
///The kind of feedback rows the file contains.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CashAdvanceFeedbackType {
    #[serde(rename = "DECISION")]
    Decision,
    #[serde(rename = "REPAYMENT")]
    Repayment,
}
