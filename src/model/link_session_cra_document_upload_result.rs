use serde::{Serialize, Deserialize};
///Deprecated. The details of a document upload CRA session in Link. The CRA document upload flow was never released, so this field is always `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinkSessionCraDocumentUploadResult {
    ///The number of bank statements uploaded by the user.
    pub num_bank_statements_uploaded: i64,
}
impl std::fmt::Display for LinkSessionCraDocumentUploadResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
