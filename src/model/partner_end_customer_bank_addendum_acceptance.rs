use serde::{Serialize, Deserialize};
///The bank addendum acceptance for the end customer.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PartnerEndCustomerBankAddendumAcceptance {
    ///Denotes whether the end customer has accepted the bank addendum terms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_accepted: Option<bool>,
    ///The timestamp of when the end customer accepted the bank addendum in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format (`YYYY-MM-DDTHH:mm:ssZ`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_agreement_timestamp: Option<chrono::DateTime<chrono::Utc>>,
    ///The IP address of the end customer when they accepted the bank addendum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_ip_address: Option<String>,
}
impl std::fmt::Display for PartnerEndCustomerBankAddendumAcceptance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
