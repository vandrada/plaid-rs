use serde::{Serialize, Deserialize};
///The credit bureau that provided the base FICO score.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraUltraFicoBureau {
    #[serde(rename = "EQUIFAX")]
    Equifax,
    #[serde(rename = "EXPERIAN")]
    Experian,
    #[serde(rename = "TRANSUNION")]
    Transunion,
}
