use serde::{Serialize, Deserialize};
use super::{
    PartnerEndCustomerProductStatuses, PartnerEndCustomerRequirementsDue,
    PartnerEndCustomerStatus,
};
///The details for an end customer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaPartnerEndCustomer {
    ///The company name associated with the end customer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    ///Mapping of product names to their current status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_statuses: Option<PartnerEndCustomerProductStatuses>,
    ///A list of fields that are still required to be submitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requirements_due: Option<PartnerEndCustomerRequirementsDue>,
    /**The status of the given end customer.

`UNDER_REVIEW`: The end customer has been created and enabled in the Sandbox environment. The end customer must be manually reviewed by the Plaid team before it can be enabled in Production, at which point its status will automatically transition to `PENDING_ENABLEMENT` or `DENIED`.

`PENDING_ENABLEMENT`: The end customer is ready to be fully enabled in the Production environment. Call the `/partner/customer/enable` endpoint to enable the end customer in full Production.

`ACTIVE`: The end customer has been fully enabled in all environments.

`DENIED`: The end customer has been created and enabled in the Sandbox environment, but it did not pass review by the Plaid team and therefore cannot be enabled for Production access. Talk to your account manager for more information.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<PartnerEndCustomerStatus>,
}
impl std::fmt::Display for BetaPartnerEndCustomer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
