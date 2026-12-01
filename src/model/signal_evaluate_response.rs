use serde::{Serialize, Deserialize};
use super::{
    RiskProfile, Ruleset, SignalEvaluateCoreAttributes, SignalScores, SignalWarning,
};
///SignalEvaluateResponse defines the response schema for `/signal/evaluate`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalEvaluateResponse {
    /**The core attributes object contains additional data that can be used to assess the ACH return risk.

If using a Balance-only ruleset, only `available_balance` and `current_balance` will be returned as core attributes. If using a Signal Transaction Scores ruleset, over 80 core attributes will be returned. Examples of attributes include:

`available_balance` and `current_balance`: The balance in the ACH transaction funding account

`days_since_first_plaid_connection`: The number of days since the first time the Item was connected to an application via Plaid

`plaid_connections_count_7d`: The number of times the Item has been connected to applications via Plaid over the past 7 days

`plaid_connections_count_30d`: The number of times the Item has been connected to applications via Plaid over the past 30 days

`total_plaid_connections_count`: The number of times the Item has been connected to applications via Plaid

`is_savings_or_money_market_account`: Indicates whether the ACH transaction funding account is a savings/money market account

For the full list and detailed documentation of core attributes available, or to request that core attributes not be returned, contact sales or your Plaid account manager.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub core_attributes: Option<SignalEvaluateCoreAttributes>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///RiskProfile is deprecated, use `ruleset` instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk_profile: Option<RiskProfile>,
    ///Details about the transaction result after evaluation by the requested Ruleset. If a `ruleset_key` is not provided, for customers who began using Signal Transaction Scores before October 15, 2025, by default, this field will be omitted. To learn more, see [Signal Rules](https://plaid.com/docs/signal/signal-rules/).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruleset: Option<Ruleset>,
    ///Risk scoring details broken down by risk category. When using a Balance-only ruleset, this object will not be returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scores: Option<SignalScores>,
    ///If bank information was not available to be used in the Signal Transaction Scores model, this array contains warnings describing why bank data is missing. If you want to receive an API error instead of results in the case of missing bank data, file a support ticket or contact your Plaid account manager.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<SignalWarning>,
}
impl std::fmt::Display for SignalEvaluateResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
