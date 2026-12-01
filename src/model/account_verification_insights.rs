use serde::{Serialize, Deserialize};
use super::{
    AccountVerificationInsightsAccountNumberFormat,
    AccountVerificationInsightsNetworkStatus, AccountVerificationInsightsPreviousReturns,
};
///Insights from performing database verification for the account. Only returned for Auth Items using Database Auth.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountVerificationInsights {
    /**Indicator of account number format validity for institution.

`valid`: indicates that the account number has a correct format for the institution.

`invalid`: indicates that the account number has an incorrect format for the institution.

`unknown`: indicates that there was not enough information to determine whether the format is correct for the institution.*/
    pub account_number_format: AccountVerificationInsightsAccountNumberFormat,
    ///Indicates the score of the name match between the given name provided during database verification (available in the [`verification_name`](https://plaid.com/docs/api/products/auth/#auth-get-response-accounts-verification-name) field if using standard Database Auth, or provided in the request if using `/auth/verify`) and matched Plaid network accounts. If defined, will be a value between 0 and 100. Will be undefined if name matching was not enabled for the database verification session or if there were no eligible Plaid network matches to compare the given name with. For Items at Canadian institutions, name matching is not currently supported, so this field will always be omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_match_score: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network_status: Option<AccountVerificationInsightsNetworkStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_returns: Option<AccountVerificationInsightsPreviousReturns>,
}
impl std::fmt::Display for AccountVerificationInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
