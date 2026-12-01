use serde::{Serialize, Deserialize};
///An object representing Layer-related metadata for the requested user.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NetworkStatusGetResponseLayer {
    ///Indicates if the user is eligible for a Layer session.
    pub eligible: bool,
}
impl std::fmt::Display for NetworkStatusGetResponseLayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
