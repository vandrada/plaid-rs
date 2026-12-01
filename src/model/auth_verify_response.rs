use serde::{Serialize, Deserialize};
use super::AccountVerificationInsights;
///AuthVerifyResponse defines the response schema for `/auth/verify`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthVerifyResponse {
    ///The `item_id` value of the Item created for verification. If numbers data provided is invalid, an Item may not be created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///Insights from performing database verification for the account. Only returned for Auth Items using Database Auth.
    pub verification_insights: AccountVerificationInsights,
    /**Indicates the Item's database verification status. Possible values are:

`database_insights_fail`: The Item's numbers have been verified using Plaid's data sources and have signal for being invalid and/or have no signal for being valid. Typically this indicates that the routing number is invalid, the account number does not match the account number format associated with the routing number, or the account has been reported as closed or frozen. Only returned for Auth Items created via Database Auth.

`database_insights_pass`: The Item's numbers have been verified using Plaid's data sources: the routing and account number match a routing and account number of an account recognized on the Plaid network, and the account is not known by Plaid to be frozen or closed. Only returned for Auth Items created via Database Auth.

`database_insights_pass_with_caution`: The Item's numbers have been verified using Plaid's data sources and have some signal for being valid: the routing and account number were not recognized on the Plaid network, but the routing number is valid and the account number is a potential valid account number for that routing number. Only returned for Auth Items created via Database Auth.*/
    pub verification_status: String,
}
impl std::fmt::Display for AuthVerifyResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
