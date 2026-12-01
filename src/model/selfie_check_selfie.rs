use serde::{Serialize, Deserialize};
use super::{SelfieAnalysis, SelfieCapture, SelfieStatus};
///Captures and analysis from a user's selfie.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfieCheckSelfie {
    ///High level descriptions of how the associated selfie was processed. If a selfie fails verification, the details in the `analysis` object should help clarify why the selfie was rejected.
    pub analysis: SelfieAnalysis,
    ///The `attempt` field begins with 1 and increments with each subsequent selfie upload.
    pub attempt: i64,
    ///The image or video capture of a selfie. Only one of `image_url` or `video_url` will be populated per selfie. In the vast majority of sessions Plaid records a short video of the user, so `video_url` is populated and `image_url` is `null`. `image_url` is only populated in the rare passive-liveness fallback case, where the user's device could not complete the standard video liveness capture (for example, a camera or streaming error) and submitted a single still image instead.
    pub capture: SelfieCapture,
    ///An outcome status for this specific selfie. Distinct from the overall `selfie_check.status` that summarizes the verification outcome from one or more selfies.
    pub status: SelfieStatus,
}
impl std::fmt::Display for SelfieCheckSelfie {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
