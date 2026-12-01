use serde::{Serialize, Deserialize};
use super::{PaymentInitiationAddress, RecipientBacsInResponse};
///PaymentInitiationRecipient defines a payment initiation recipient
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PaymentInitiationRecipient {
    ///The optional address of the payment recipient's bank account. Required by most institutions outside of the UK.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<PaymentInitiationAddress>,
    ///An object containing a Bacs account number and sort code. If either value isn't available, it's returned as an empty string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bacs: Option<RecipientBacsInResponse>,
    ///The International Bank Account Number (IBAN) for the recipient.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iban: Option<String>,
    ///The name of the recipient.
    pub name: String,
    ///The ID of the recipient.
    pub recipient_id: String,
}
impl std::fmt::Display for PaymentInitiationRecipient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
