use serde::{Serialize, Deserialize};
///The outcome status for the associated Identity Verification attempt's `selfie_check` step. This field will be `success` if `steps.selfie_check` is `success` or `manually_approved`, and `failed` if `steps.selfie_check` is `failed` or `manually_rejected`.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum SelfieCheckStatus {
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "failed")]
    Failed,
}
