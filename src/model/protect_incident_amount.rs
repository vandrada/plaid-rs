use serde::{Serialize, Deserialize};
///The monetary amount associated with the incident.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectIncidentAmount {
    ///The ISO-4217 currency code of the incident amount. Defaults to `USD` if not specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The monetary value of the incident amount.
    pub value: f64,
}
impl std::fmt::Display for ProtectIncidentAmount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
