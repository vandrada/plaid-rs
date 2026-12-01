use serde::{Serialize, Deserialize};
use super::{ProtectDeviceModelInputs, ProtectLinkModelInputs};
///Inputs required by certain Trust Index models. The `link` field is required for link-session models. Other model families (including cash-advance) are identified by `user` alone and do not use this object.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectModelInputs {
    ///Inputs for device Trust Index models.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<ProtectDeviceModelInputs>,
    ///Inputs for link session Trust Index models.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<ProtectLinkModelInputs>,
}
impl std::fmt::Display for ProtectModelInputs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
