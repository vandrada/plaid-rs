use serde::{Serialize, Deserialize};
///The webhook types that can be fired by this test endpoint.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum SandboxUserFireWebhookType {
    #[serde(rename = "CHECK_REPORT")]
    CheckReport,
}
