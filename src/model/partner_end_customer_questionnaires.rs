use serde::{Serialize, Deserialize};
use super::PartnerEndCustomerCraQuestionnaire;
///The questionnaires for the end customer.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PartnerEndCustomerQuestionnaires {
    ///The CRA questionnaire for the end customer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cra: Option<PartnerEndCustomerCraQuestionnaire>,
}
impl std::fmt::Display for PartnerEndCustomerQuestionnaires {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
