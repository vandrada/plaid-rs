use serde::{Serialize, Deserialize};
///The version of the credit profile report to retrieve.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraCreditProfileReportVersion {
    #[serde(rename = "v1")]
    V1,
}
