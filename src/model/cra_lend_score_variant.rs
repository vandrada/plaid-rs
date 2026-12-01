use serde::{Serialize, Deserialize};
///The variant identifier for a LendScore result.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraLendScoreVariant {
    #[serde(rename = "GENERALIST")]
    Generalist,
    #[serde(rename = "AUTO")]
    Auto,
    #[serde(rename = "MORTGAGE")]
    Mortgage,
    #[serde(rename = "SHORT_TERM_LOANS")]
    ShortTermLoans,
    #[serde(rename = "ARC")]
    Arc,
}
