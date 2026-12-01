use serde::{Serialize, Deserialize};
use super::{SelfieCheckSelfie, SelfieCheckStatus};
///Additional information for the `selfie_check` step. This field will be `null` unless `steps.selfie_check` has reached a terminal state of `success`, `failed`, `manually_approved`, or `manually_rejected`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfieCheck {
    ///An array of selfies submitted to the `selfie_check` step. Each entry represents one user submission.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub selfies: Vec<SelfieCheckSelfie>,
    ///The outcome status for the associated Identity Verification attempt's `selfie_check` step. This field will be `success` if `steps.selfie_check` is `success` or `manually_approved`, and `failed` if `steps.selfie_check` is `failed` or `manually_rejected`.
    pub status: SelfieCheckStatus,
}
impl std::fmt::Display for SelfieCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
