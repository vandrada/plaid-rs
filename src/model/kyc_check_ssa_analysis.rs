use serde::{Serialize, Deserialize};
use super::KycCheckSsaMatchStatus;
/**Results from a Social Security Administration (SSA) electronic Consent Based Social Security Number Verification (eCBSV) check.
Null for non-US verifications or when no SSA check ran.

SSA `match` and `no_match` override the proprietary result in `kyc_check.id_number.summary`.
`is_deceased: true` sets that summary to `no_match`, regardless of the SSA match result.
If SSA returns `no_data` without a deceased result, the summary keeps the proprietary result.*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KycCheckSsaAnalysis {
    ///Whether the person's date of birth matches SSA records. `no_data` indicates that this field result is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_of_birth_match: Option<KycCheckSsaMatchStatus>,
    ///Whether the Social Security Administration reported the person as deceased. Null when the status is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_deceased: Option<bool>,
    /**The Social Security Administration (SSA) match result for the person's name, date of birth, and Social Security number.

`match` indicates that the provided information matches SSA records.

`no_match` indicates that the provided information does not match SSA records.

`no_data` indicates that no SSA match result is available.*/
    #[serde(rename = "match")]
    pub match_: KycCheckSsaMatchStatus,
    ///Whether the person's name matches SSA records. `no_data` indicates that this field result is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_match: Option<KycCheckSsaMatchStatus>,
    ///The match result when SSA does not disclose individual field results. `no_data` indicates that this field result is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_match: Option<KycCheckSsaMatchStatus>,
    ///Whether the person's Social Security number matches SSA records. `no_data` indicates that this field result is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ssn_match: Option<KycCheckSsaMatchStatus>,
}
impl std::fmt::Display for KycCheckSsaAnalysis {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
