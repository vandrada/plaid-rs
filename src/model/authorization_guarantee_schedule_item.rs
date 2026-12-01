use serde::{Serialize, Deserialize};
///A single entry in an authorization's adaptive guarantee settlement schedule, describing one tranche of guaranteed funds.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthorizationGuaranteeScheduleItem {
    ///The guaranteed amount for this schedule entry (decimal string with two digits of precision e.g. "10.00").
    pub amount: String,
    ///The number of business days in the observation window for this tranche. `0` when the tranche is not subject to an observation window.
    pub observation_window_business_days: i64,
}
impl std::fmt::Display for AuthorizationGuaranteeScheduleItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
