use serde::{Serialize, Deserialize};
///The object containing data about the income provider.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVerificationIncomeProvider {
    ///Indicates whether the income provider name is normalized by comparing it against a canonical set of known providers.
    pub is_normalized: bool,
    ///The name of the income provider.
    pub name: String,
}
impl std::fmt::Display for CraVerificationIncomeProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
