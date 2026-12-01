use serde::{Serialize, Deserialize};
use super::Products;
///A product included in a Consumer Report, along with the version that was generated.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditProduct {
    pub product: Products,
    ///A string that specifies a particular version of a CRA product.
    pub version: String,
}
impl std::fmt::Display for CreditProduct {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
