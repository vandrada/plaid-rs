use serde::{Serialize, Deserialize};
use super::PaymentInitiationAddress;
///The original source of the funds. This field is required by local regulation for certain businesses (e.g. money remittance) to send payouts to recipients in the EU and UK.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OriginatingFundSource {
    ///The account number from which the funds are sourced.
    pub account_number: String,
    ///The optional address of the payment recipient's bank account. Required by most institutions outside of the UK.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<PaymentInitiationAddress>,
    ///The Business Identifier Code, also known as SWIFT code, for this bank account.
    pub bic: String,
    ///The full name associated with the source of the funds.
    pub full_name: String,
}
impl std::fmt::Display for OriginatingFundSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
