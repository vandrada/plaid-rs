use serde::{Serialize, Deserialize};
///Rules are run in numerical order. The first rule with a logic match is triggered. These are the details of that rule.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RuleDetails {
    ///A string key, defined within the Dashboard, used to trigger programmatic behavior for a certain result. For instance, you could optionally choose to define a "3-day-hold" `custom_action_key` for an ACCEPT result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_action_key: Option<String>,
    ///An optional message attached to the triggered rule, defined within the Dashboard, for your internal use. Useful for debugging, such as "Account appears to be closed."
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub internal_note: Option<String>,
}
impl std::fmt::Display for RuleDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
