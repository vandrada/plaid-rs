use serde::{Serialize, Deserialize};
use super::{CounterpartyNumbersBacs, CounterpartyNumbersInternational};
/**Account numbers associated with the counterparty, when available.
This field is currently only filled in for select financial institutions in Europe.*/
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CounterpartyNumbers {
    ///Identifying information for a UK bank account via Bacs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bacs: Option<CounterpartyNumbersBacs>,
    ///Account numbers using the International Bank Account Number and BIC/SWIFT code format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub international: Option<CounterpartyNumbersInternational>,
}
impl std::fmt::Display for CounterpartyNumbers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
