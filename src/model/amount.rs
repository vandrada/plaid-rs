use serde::{Serialize, Deserialize};
///A monetary amount and its currency.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Amount {
    ///The ISO-4217 currency code of the amount. Defaults to USD if not specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The amount value.
    pub value: f64,
}
impl std::fmt::Display for Amount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
