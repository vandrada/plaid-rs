use serde::{Serialize, Deserialize};
use super::{FraudAttributes, ProtectComputeSubscores};
///Response object for /protect/compute
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectComputeResponse {
    ///Event fraud attributes as an arbitrary set of key-value pairs. The set of attributes returned varies by model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<FraudAttributes>,
    ///The versioned name of the Trust Index model used for scoring.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///The Trust Index score, on a 0-100 scale where higher values indicate lower risk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<i64>,
    ///Per-bucket subscores returned alongside the overall Trust Index score. For cash-advance models, each key maps to an amount-bucket subscore (0-100); higher values indicate lower fraud risk. Only buckets that were scored are included in the response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscores: Option<ProtectComputeSubscores>,
    ///The timestamp when the Trust Index score and fraud attributes were computed, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format, e.g. `"2017-09-14T14:42:19.350Z"`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<chrono::DateTime<chrono::Utc>>,
}
impl std::fmt::Display for ProtectComputeResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
