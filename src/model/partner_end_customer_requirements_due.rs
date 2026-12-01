use serde::{Serialize, Deserialize};
use super::PartnerEndCustomerRequirementDue;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PartnerEndCustomerRequirementsDue(pub Vec<PartnerEndCustomerRequirementDue>);
