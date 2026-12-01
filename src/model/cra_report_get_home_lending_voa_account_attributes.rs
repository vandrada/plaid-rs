use serde::{Serialize, Deserialize};
///Attributes derived for an account. May be `null` if attributes were not available.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetHomeLendingVoaAccountAttributes {
    ///Whether the account is predicted to be the user's primary account, based on an Item-level view of the user's transaction history. At most one account per account type across the user's Items is `true`. `null` if the prediction could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_primary_account: Option<bool>,
    ///A value from 0 to 1 expressing confidence that the account is the user's primary account; higher is more confident. `null` if the score could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_account_score: Option<f64>,
}
impl std::fmt::Display for CraReportGetHomeLendingVoaAccountAttributes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
