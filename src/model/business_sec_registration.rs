use serde::{Serialize, Deserialize};
///An SEC EDGAR registration the data provider linked to the business.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessSecRegistration {
    ///The registrant's SEC Central Index Key (CIK). `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cik: Option<String>,
    ///The registrant's page on SEC EDGAR. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edgar_url: Option<String>,
    ///The exchanges the registrant's securities trade on. Empty when the registrant has no listed securities.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exchanges: Vec<String>,
    ///The registrant's ticker symbols. Empty when the registrant has no listed securities.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tickers: Vec<String>,
}
impl std::fmt::Display for BusinessSecRegistration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
