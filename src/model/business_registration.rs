use serde::{Serialize, Deserialize};
use super::{
    BusinessRegisteredAgent, BusinessRegistrationAddressNullable,
    BusinessRegistrationOfficer, BusinessRegistrationStatus, BusinessRegistrationType,
};
///A registration of the business with a US state, as the data provider reported it. `issue_date`, `inactive_date`, and `dissolution_date` are each `null` when not available.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessRegistration {
    ///An address the data provider listed on a registration, for the registration itself or for its registered agent. `null` when the provider listed none. The provider returns a single street line, so `street2` is always `null`. `country` is always `US`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<BusinessRegistrationAddressNullable>,
    ///A date in the format YYYY-MM-DD (RFC 3339 Section 5.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dissolution_date: Option<chrono::NaiveDate>,
    ///The file number the state assigned to the registration. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_number: Option<String>,
    ///A date in the format YYYY-MM-DD (RFC 3339 Section 5.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inactive_date: Option<chrono::NaiveDate>,
    ///A date in the format YYYY-MM-DD (RFC 3339 Section 5.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue_date: Option<chrono::NaiveDate>,
    ///The US state of the registration, as a subdivision code such as `IN`. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jurisdiction: Option<String>,
    ///The business name on the registration. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    ///The officers listed on the registration.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub officers: Vec<BusinessRegistrationOfficer>,
    ///The registered agent the data provider listed on the registration. `null` when the provider listed none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registered_agent: Option<BusinessRegisteredAgent>,
    ///The registration's standing in the state's own words, such as `In Good Standing`. The wording varies by state; read `status` for a normalized value. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standing: Option<String>,
    ///Whether the registration is `active` or `inactive`, as the data provider normalized the state's standing. `unknown` means the provider could not tell. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<BusinessRegistrationStatus>,
    ///Whether the registration is `domestic`, in the state where the business was first registered, or `foreign`, in another state where it registered to operate. `unknown` means the data provider could not tell. `null` when not available.
    #[serde(rename = "type")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_: Option<BusinessRegistrationType>,
}
impl std::fmt::Display for BusinessRegistration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
