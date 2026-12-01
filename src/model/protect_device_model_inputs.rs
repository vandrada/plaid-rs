use serde::{Serialize, Deserialize};
///Inputs for device Trust Index models.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectDeviceModelInputs {
    ///A unique identifier for the device session started via the Protect SDK, used to compute a Trust Index score and fraud attributes.
    pub device_session_id: String,
}
impl std::fmt::Display for ProtectDeviceModelInputs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
