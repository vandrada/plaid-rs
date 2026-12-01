use serde::{Serialize, Deserialize};
use super::BusinessRegistrationAddressNullable;
///The registered agent the data provider listed on the registration. `null` when the provider listed none.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessRegisteredAgent {
    ///An address the data provider listed on a registration, for the registration itself or for its registered agent. `null` when the provider listed none. The provider returns a single street line, so `street2` is always `null`. `country` is always `US`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<BusinessRegistrationAddressNullable>,
    ///The registered agent's name. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
impl std::fmt::Display for BusinessRegisteredAgent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
