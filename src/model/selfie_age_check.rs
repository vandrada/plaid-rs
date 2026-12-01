use serde::{Serialize, Deserialize};
use super::SelfieAgeCheckStatus;
///Age-estimation results from the selfie capture. This field is `null` when an age range could not be estimated from the selfie capture.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfieAgeCheck {
    ///Lower bound of the estimated age range from the selfie capture.
    pub age_estimate_lower_bound: i64,
    ///Upper bound of the estimated age range from the selfie capture.
    pub age_estimate_upper_bound: i64,
    ///The user's age at the time of the selfie capture, calculated from the date of birth submitted during Identity Verification. If multiple date of birth sources are available, the date of birth submitted in the flow session takes priority over the document date of birth. This field is `null` when the date of birth is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reported_age: Option<i64>,
    /**An enum indicating whether the reported age aligns with the estimated selfie capture age range.

`match` indicates that the reported age falls within the estimated selfie capture age range.

`warning` indicates that the reported age falls outside the estimated selfie capture age range, but is close enough that the result should be reviewed.

`no_match` indicates that the reported age falls far outside the estimated selfie capture age range.

`no_data` indicates that there was not enough data available at age-estimation time to compare the reported age against the estimated selfie capture age range.*/
    pub status: SelfieAgeCheckStatus,
}
impl std::fmt::Display for SelfieAgeCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
