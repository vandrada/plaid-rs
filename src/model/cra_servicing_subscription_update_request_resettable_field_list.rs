use serde::{Serialize, Deserialize};
use super::CraServicingSubscriptionUpdateRequestResettableField;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraServicingSubscriptionUpdateRequestResettableFieldList(
    pub Vec<CraServicingSubscriptionUpdateRequestResettableField>,
);
