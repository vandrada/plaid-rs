use serde::{Serialize, Deserialize};
///A transfer limit amount and its currency.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserTransferLimitAmount {
    ///The ISO-4217 currency code of the limit. Currently always `USD`.
    pub iso_currency_code: String,
    ///The limit in dollars, formatted as a decimal string with two digits of precision (for example, `"150.25"` represents $150.25).
    pub value: String,
}
impl std::fmt::Display for UserTransferLimitAmount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
