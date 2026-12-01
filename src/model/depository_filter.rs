use serde::{Serialize, Deserialize};
use super::{DepositoryAccountSubtypes, LimitedPurposeTypes};
///A filter to apply to `depository`-type accounts
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DepositoryFilter {
    ///An array of account subtypes to display in Link. If not specified, all account subtypes will be shown. For a full list of valid types and subtypes, see the [Account schema](https://plaid.com/docs/api/accounts#account-type-schema).
    pub account_subtypes: DepositoryAccountSubtypes,
    ///An array of limited purpose types. Restricts which kinds of limited purpose checking accounts may be connected in Link to prevent users from connecting them for unsupported use cases. Only allowed when `limited purpose checking` is in `account_subtypes`. If omitted or empty while `limited purpose checking` is in `account_subtypes`, only `GENERAL_PURPOSE` limited purpose checking accounts may be connected. `GENERAL_PURPOSE` accounts may be connected with any `limited_purpose_types` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limited_purpose_types: Option<LimitedPurposeTypes>,
}
impl std::fmt::Display for DepositoryFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
