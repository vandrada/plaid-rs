use serde::{Serialize, Deserialize};
///Allows specifying the metadata of the test account
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Meta {
    ///The annual percentage yield (APY) to report on the account, expressed as a percentage (e.g. `4.25` means 4.25%). Applies to interest-bearing depository accounts. If omitted, savings, money market, CD, cash management, and HSA accounts report a generated APY, and other accounts report none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apy: Option<f64>,
    ///The account's limit
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
    ///The account's mask. Should be an empty string or a string of 2-4 alphanumeric characters. This allows you to model a mask which does not match the account number (such as with a virtual account number).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<String>,
    ///The account's name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    ///The account's official name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official_name: Option<String>,
}
impl std::fmt::Display for Meta {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
