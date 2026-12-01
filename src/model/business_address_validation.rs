use serde::{Serialize, Deserialize};
use super::{
    BusinessAddressDeliverabilityNullable, BusinessAddressValidationLevel,
    BusinessStandardizedAddress,
};
///How the data provider standardized and validated the submitted address. `null` when the provider returned neither a validation level nor a standardized address. Only US addresses are validated, so this is always `null` when the submitted address is outside the US.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessAddressValidation {
    ///Delivery details for the standardized address, as reported by the data provider. `null` when `standardized_address` is `null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deliverability: Option<BusinessAddressDeliverabilityNullable>,
    ///How completely the data provider validated the submitted address against postal records. `full`: the whole address, including any unit, matched a known deliverable address. `partial`: only part of the address matched, for example the building but not the suite. `invalid`: the address could not be matched to a known address. `null` when the provider returned a standardized address without a validation level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<BusinessAddressValidationLevel>,
    ///The submitted address as the data provider standardized it. `null` when the provider returned a validation level without a standardized address. The provider returns a single street line, so `street2` is always `null`. `country` is always `US`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standardized_address: Option<BusinessStandardizedAddress>,
}
impl std::fmt::Display for BusinessAddressValidation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
