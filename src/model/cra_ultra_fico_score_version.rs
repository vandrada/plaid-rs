use serde::{Serialize, Deserialize};
///The version of the UltraFICO score.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraUltraFicoScoreVersion {
    #[serde(rename = "1.0")]
    CraUltraFicoScoreVersion10,
}
