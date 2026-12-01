use serde::{Serialize, Deserialize};
///Identifying information for transferring holdings from a 401k account to another 401k account or IRA via the manual 401k rollover process.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NumbersRetirement401K {
    ///The full account number for the account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    ///The Plaid account ID associated with the account numbers
    pub account_id: String,
    ///The plan number for the employer's 401k retirement plan
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
}
impl std::fmt::Display for NumbersRetirement401K {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
