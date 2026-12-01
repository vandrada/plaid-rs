use serde::{Serialize, Deserialize};
use super::{NumbersInternationalIban, RecipientBacsInResponse};
///An object representing the e-wallet account numbers
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WalletNumbers {
    ///An object containing a Bacs account number and sort code. If either value isn't available, it's returned as an empty string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bacs: Option<RecipientBacsInResponse>,
    ///Account numbers using the International Bank Account Number and BIC/SWIFT code format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub international: Option<NumbersInternationalIban>,
}
impl std::fmt::Display for WalletNumbers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
