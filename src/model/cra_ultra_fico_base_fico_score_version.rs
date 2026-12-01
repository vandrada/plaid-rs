use serde::{Serialize, Deserialize};
///The version of the base FICO score model.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraUltraFicoBaseFicoScoreVersion {
    #[serde(rename = "8")]
    CraUltraFicoBaseFicoScoreVersion8,
    #[serde(rename = "9")]
    CraUltraFicoBaseFicoScoreVersion9,
    #[serde(rename = "10")]
    CraUltraFicoBaseFicoScoreVersion10,
    #[serde(rename = "10T")]
    CraUltraFicoBaseFicoScoreVersion10T,
}
