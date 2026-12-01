use serde::{Serialize, Deserialize};
use super::RecipientBacsInResponse;
///Details about external payment refund
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExternalPaymentRefundDetails {
    ///An object containing a Bacs account number and sort code. If either value isn't available, it's returned as an empty string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bacs: Option<RecipientBacsInResponse>,
    ///The International Bank Account Number (IBAN) for the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iban: Option<String>,
    ///The name of the account holder.
    pub name: String,
}
impl std::fmt::Display for ExternalPaymentRefundDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
