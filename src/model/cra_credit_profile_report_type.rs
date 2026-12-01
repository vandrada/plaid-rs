use serde::{Serialize, Deserialize};
///The product type for the credit profile report request.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraCreditProfileReportType {
    #[serde(rename = "QUALIFY")]
    Qualify,
}
