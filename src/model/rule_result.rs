use serde::{Serialize, Deserialize};
/**The result of the rule that was triggered for this transaction.

`ACCEPT`: Accept the transaction for processing.

`REROUTE`: Reroute the transaction to a different payment method, as this transaction is too risky.

`REVIEW`: Review the transaction before proceeding.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum RuleResult {
    #[serde(rename = "ACCEPT")]
    Accept,
    #[serde(rename = "REROUTE")]
    Reroute,
    #[serde(rename = "REVIEW")]
    Review,
}
