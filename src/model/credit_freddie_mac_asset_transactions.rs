use serde::{Serialize, Deserialize};
use super::CreditFreddieMacAssetTransaction;
///Documentation not found in the MISMO model viewer and not provided by Freddie Mac.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreditFreddieMacAssetTransactions {
    ///The transactions associated with the account. In CRA reports, investment transactions may be excluded when recent investment data was unavailable at report generation. Other account transactions remain included.
    #[serde(rename = "ASSET_TRANSACTION")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asset_transaction: Vec<CreditFreddieMacAssetTransaction>,
}
impl std::fmt::Display for CreditFreddieMacAssetTransactions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
