use serde::{Serialize, Deserialize};
use super::{IdentityMatchListAttemptScore, IdentityMatchListOutcome};
///A Link-originated Identity Match attempt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityMatchListAttempt {
    ///Identifier for the Identity Match attempt.
    pub attempt_id: String,
    ///Time at which the attempt was created.
    pub created_at: chrono::DateTime<chrono::Utc>,
    ///Item ID associated with the attempt. Null if the ID is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    ///Link customization that supplied the ruleset.
    pub link_customization_name: String,
    ///Link session that produced the attempt.
    pub link_session_id: String,
    /**The Identity Match decision for the attempt.

`PASS`: The decision was to allow the user to continue.
`FAIL`: The decision was to block the user.
`UNKNOWN`: The attempt's decision is unavailable or unrecognized.*/
    pub outcome: IdentityMatchListOutcome,
    ///Account ID associated with a `PASS` outcome. Null for `FAIL` or `UNKNOWN` outcomes, or if the ID is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome_account_id: Option<String>,
    ///Revision of the Identity Match ruleset that was applied.
    pub ruleset_revision: i64,
    ///Per-account match scores. Empty if the attempt data is unavailable.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scores: Vec<IdentityMatchListAttemptScore>,
}
impl std::fmt::Display for IdentityMatchListAttempt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
