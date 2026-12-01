use serde::{Serialize, Deserialize};
///Whether every requested Prism product was generated. `PARTIAL_SUCCESS` means at least one succeeded and at least one did not; the ones that did not carry their own `error_reason`.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraReportGetPrismStatus {
    #[serde(rename = "SUCCESS")]
    Success,
    #[serde(rename = "PARTIAL_SUCCESS")]
    PartialSuccess,
    #[serde(rename = "ERROR")]
    Error,
}
