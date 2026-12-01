use serde::{Serialize, Deserialize};
///Account numbers using the International Bank Account Number and BIC/SWIFT code format.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CounterpartyNumbersInternational {
    ///Business Identifier Code (BIC) for this counterparty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bic: Option<String>,
    ///International Bank Account Number (IBAN).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iban: Option<String>,
}
impl std::fmt::Display for CounterpartyNumbersInternational {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
