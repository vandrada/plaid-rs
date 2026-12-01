use serde::{Serialize, Deserialize};
///RiskProfile is deprecated, use `ruleset` instead.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RiskProfile {
    ///The key of the risk profile used for this transaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    ///Legacy method of inspecting the result of the ruleset. New integrations should simply use the "result" property instead. This value will be omitted if you do not have a live existing integration with rules using this field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
}
impl std::fmt::Display for RiskProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
