use serde::{Serialize, Deserialize};
///The name of a field that can be reset back to its default value.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraServicingSubscriptionUpdateRequestResettableField {
    #[serde(rename = "webhook")]
    Webhook,
}
