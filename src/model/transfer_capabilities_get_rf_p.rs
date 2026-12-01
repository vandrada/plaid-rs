use serde::{Serialize, Deserialize};
///Contains the supported service types in RfP
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TransferCapabilitiesGetRfP {
    ///When `true`, the linked Item's institution supports RfP debit transfer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub debit: Option<bool>,
    ///The currency of the `max_amount`, e.g. "USD".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The maximum amount (decimal string with two digits of precision e.g. "10.00") for originating RfP transfers with the given institution.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_amount: Option<String>,
}
impl std::fmt::Display for TransferCapabilitiesGetRfP {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
