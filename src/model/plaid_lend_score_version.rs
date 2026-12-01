use serde::{Serialize, Deserialize};
///The version of the LendScore to use. Required if using LendScore.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum PlaidLendScoreVersion {
    #[serde(rename = "v2.0")]
    V20,
    #[serde(rename = "LS1")]
    Ls1,
}
