use serde::{Serialize, Deserialize};
///The types of GSE Reports supported by the Plaid API
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum GseReportType {
    #[serde(rename = "VOA")]
    Voa,
    #[serde(rename = "EMPLOYMENT_REFRESH")]
    EmploymentRefresh,
}
