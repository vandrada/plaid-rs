use serde::{Serialize, Deserialize};
use super::{RuleDetails, RuleResult};
///Details about the transaction result after evaluation by the requested Ruleset. If a `ruleset_key` is not provided, for customers who began using Signal Transaction Scores before October 15, 2025, by default, this field will be omitted. To learn more, see [Signal Rules](https://plaid.com/docs/signal/signal-rules/).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ruleset {
    ///The evaluated outcome for this transaction. This field is deprecated, use `result` or `triggered_rule_details.custom_action_key` instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    /**The result of the rule that was triggered for this transaction.

`ACCEPT`: Accept the transaction for processing.

`REROUTE`: Reroute the transaction to a different payment method, as this transaction is too risky.

`REVIEW`: Review the transaction before proceeding.*/
    pub result: RuleResult,
    ///The key of the Ruleset used for this transaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruleset_key: Option<String>,
    ///Rules are run in numerical order. The first rule with a logic match is triggered. These are the details of that rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggered_rule_details: Option<RuleDetails>,
}
impl std::fmt::Display for Ruleset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
