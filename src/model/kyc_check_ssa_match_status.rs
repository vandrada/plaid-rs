use serde::{Serialize, Deserialize};
/**The Social Security Administration (SSA) match result for the person's name, date of birth, and Social Security number.

`match` indicates that the provided information matches SSA records.

`no_match` indicates that the provided information does not match SSA records.

`no_data` indicates that no SSA match result is available.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum KycCheckSsaMatchStatus {
    #[serde(rename = "match")]
    Match,
    #[serde(rename = "no_match")]
    NoMatch,
    #[serde(rename = "no_data")]
    NoData,
}
