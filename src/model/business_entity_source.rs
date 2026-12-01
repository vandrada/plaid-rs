use serde::{Serialize, Deserialize};
///Where the data provider found the record: `secretary_of_state` for a Secretary of State filing, or `online` for an online source.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BusinessEntitySource {
    #[serde(rename = "secretary_of_state")]
    SecretaryOfState,
    #[serde(rename = "online")]
    Online,
}
