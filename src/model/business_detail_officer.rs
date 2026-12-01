use serde::{Serialize, Deserialize};
use super::BusinessEntitySource;
///An officer the data provider attributes to the business.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessDetailOfficer {
    ///The US states the officer is registered in, as subdivision codes such as `IN`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub jurisdictions: Vec<String>,
    ///The officer's name, as the data provider reported it. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    ///Where the data provider found the officer. Empty when the provider did not say.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<BusinessEntitySource>,
    ///The officer's titles, as the data provider reported them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub titles: Vec<String>,
}
impl std::fmt::Display for BusinessDetailOfficer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
