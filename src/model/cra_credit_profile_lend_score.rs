use serde::{Serialize, Deserialize};
///An individual LendScore result within a credit profile report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCreditProfileLendScore {
    ///Human-readable description of why the LendScore could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_reason: Option<String>,
    ///The reasons for an individual having risk according to the LendScore. For a full list of possible reason codes and a mapping of reason codes to human-readable reasons, contact your Plaid account manager. Different LendScore versions will use different sets of reason codes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reason_codes: Vec<String>,
    ///The score returned by the LendScore model. Will be an integer in the range 1 to 99. Higher scores indicate lower credit risk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<i64>,
    ///The variant identifier for this LendScore result.
    pub variant: String,
}
impl std::fmt::Display for CraCreditProfileLendScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
