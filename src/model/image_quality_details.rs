use serde::{Serialize, Deserialize};
use super::ImageQualityOutcome;
///Details about the image quality of the document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageQualityDetails {
    /**The outcome of the blur check.

`success` - The image is sufficiently sharp.

`failed` - The image is too blurry for analysis.*/
    pub blur_check: ImageQualityOutcome,
    /**The outcome of the dimensions check.

`success` - The image meets the minimum size and resolution requirements.

`failed` - The image does not meet the minimum size or resolution requirements.*/
    pub dimensions_check: ImageQualityOutcome,
    /**The outcome of the glare check.

`success` - The image is free of glare.

`failed` - The image contains glare that may obscure document details.*/
    pub glare_check: ImageQualityOutcome,
}
impl std::fmt::Display for ImageQualityDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
