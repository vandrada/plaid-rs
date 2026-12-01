use serde::{Serialize, Deserialize};
use super::{BusinessDeliveryType, BusinessResidentialIndicator};
///Delivery details for the standardized address, as reported by the data provider. `null` when `standardized_address` is `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessAddressDeliverabilityNullable {
    ///The USPS record type of the delivery point at the address, as reported by the data provider. `street`: a street address. `firm`: an address assigned to a specific business. `general_delivery`: mail held at a post office for pickup. `high_rise`: a building with many units, such as an apartment or office building. `post_office`: a PO box. `rural_route`: a rural route or highway contract address. `null` when the provider did not report one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_type: Option<BusinessDeliveryType>,
    ///Whether the address is a Commercial Mail Receiving Agency (CMRA), such as a mailbox rental store. `null` when the provider did not report it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_cmra: Option<bool>,
    ///Whether the data provider reported the address as deliverable. `null` when the provider did not report it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_deliverable: Option<bool>,
    ///Whether the data provider classified the address as `residential` or `commercial`. `null` when the provider did not classify it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub residential_indicator: Option<BusinessResidentialIndicator>,
}
impl std::fmt::Display for BusinessAddressDeliverabilityNullable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
