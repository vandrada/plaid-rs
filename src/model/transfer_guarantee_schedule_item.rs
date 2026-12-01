use serde::{Serialize, Deserialize};
use super::AuthorizationGuaranteeScheduleItem;
///A single entry in the adaptive guarantee settlement schedule, describing one tranche of guaranteed funds. Adds `observation_window_expiration_time`, which is only known once a transfer is created.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TransferGuaranteeScheduleItem {
    ///A single entry in an authorization's adaptive guarantee settlement schedule, describing one tranche of guaranteed funds.
    #[serde(flatten)]
    pub authorization_guarantee_schedule_item: AuthorizationGuaranteeScheduleItem,
    ///The datetime when the observation window for this tranche expires. Present only when the tranche is subject to an observation window. This will be of the form `2006-01-02T15:04:05Z`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_window_expiration_time: Option<chrono::DateTime<chrono::Utc>>,
}
impl std::fmt::Display for TransferGuaranteeScheduleItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
impl std::ops::Deref for TransferGuaranteeScheduleItem {
    type Target = AuthorizationGuaranteeScheduleItem;
    fn deref(&self) -> &Self::Target {
        &self.authorization_guarantee_schedule_item
    }
}
impl std::ops::DerefMut for TransferGuaranteeScheduleItem {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.authorization_guarantee_schedule_item
    }
}
