use serde::{Serialize, Deserialize};
/**The Identity Match decision for the attempt.

`PASS`: The decision was to allow the user to continue.
`FAIL`: The decision was to block the user.
`UNKNOWN`: The attempt's decision is unavailable or unrecognized.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum IdentityMatchListOutcome {
    #[serde(rename = "PASS")]
    Pass,
    #[serde(rename = "FAIL")]
    Fail,
    #[serde(rename = "UNKNOWN")]
    Unknown,
}
