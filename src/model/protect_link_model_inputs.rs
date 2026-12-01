use serde::{Serialize, Deserialize};
///Inputs for link session Trust Index models.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectLinkModelInputs {
    ///A unique identifier for the Link session, used to compute a Trust Index score and fraud attributes.
    pub link_session_id: String,
    ///Controls whether transaction extraction must be complete before scoring. If `false` (default), returns a score whether or not transaction extraction is complete, as long as the link session is finished; if data has been extracted it will still be included in the score computation. If `true`, returns HTTP 400 with `error_type` = `INVALID_REQUEST` and `error_code` = `FAILED_PRECONDITION` if extraction is still in progress; once data is ready a score will be returned normally.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub require_extracted_data: Option<bool>,
}
impl std::fmt::Display for ProtectLinkModelInputs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
