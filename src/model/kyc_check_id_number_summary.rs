use serde::{Serialize, Deserialize};
use super::{KycCheckSsaAnalysis, MatchSummaryCode};
///Result summary object specifying how the `id_number` field matched.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KycCheckIdNumberSummary {
    /**Results from a Social Security Administration (SSA) electronic Consent Based Social Security Number Verification (eCBSV) check.
Null for non-US verifications or when no SSA check ran.

SSA `match` and `no_match` override the proprietary result in `kyc_check.id_number.summary`.
`is_deceased: true` sets that summary to `no_match`, regardless of the SSA match result.
If SSA returns `no_data` without a deceased result, the summary keeps the proprietary result.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ssa_verification: Option<KycCheckSsaAnalysis>,
    /**An enum indicating the match type between data provided by user and data checked against an external data source.


`match` indicates that the provided input data was a strong match against external data.

`partial_match` indicates the data approximately matched against external data. For example, "Knope" vs. "Knope-Wyatt" for last name.

`no_match` indicates that Plaid was able to perform a check against an external data source and it did not match the provided input data.

`no_data` indicates that Plaid was unable to find external data to compare against the provided input data.

`no_input` indicates that Plaid was unable to perform a check because no information was provided for this field by the end user.*/
    pub summary: MatchSummaryCode,
}
impl std::fmt::Display for KycCheckIdNumberSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
