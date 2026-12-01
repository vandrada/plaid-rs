use serde::{Serialize, Deserialize};
///Tri-state boolean status, where `no_data` indicates the check could not determine a value.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BusinessCheckBooleanStatus {
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "no_data")]
    NoData,
}
