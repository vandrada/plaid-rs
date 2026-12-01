use serde::{Serialize, Deserialize};
use super::PartnerEndCustomerCraUseCase;
///The list of use cases associated with a given permissible purpose.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PartnerEndCustomerCraUseCases {
    ///List of use cases for the given permissible purpose.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_cases: Option<Vec<PartnerEndCustomerCraUseCase>>,
}
impl std::fmt::Display for PartnerEndCustomerCraUseCases {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
