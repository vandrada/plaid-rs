use serde::{Serialize, Deserialize};
///Defines the response schema for `/protect/cash_advance/feedback/upload`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectCashAdvanceFeedbackUploadResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///A unique identifier for the upload. Retain it: it is the identifier Plaid Support uses to look up this upload.
    pub upload_id: String,
}
impl std::fmt::Display for ProtectCashAdvanceFeedbackUploadResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
