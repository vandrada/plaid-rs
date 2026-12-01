use serde::{Serialize, Deserialize};
///UserProductsTerminateResponse defines the response schema for `/user/products/terminate`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserProductsTerminateResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for UserProductsTerminateResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
