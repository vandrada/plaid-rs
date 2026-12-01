use serde::{Serialize, Deserialize};
///Type of resource permissioned on a consent grant.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FdxConsentResourceType {
    #[serde(rename = "ACCOUNT")]
    Account,
    #[serde(rename = "CUSTOMER")]
    Customer,
    #[serde(rename = "DOCUMENT")]
    Document,
}
