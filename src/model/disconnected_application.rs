use serde::{Serialize, Deserialize};
///Describes an application that a particular end user previously connected and has since disconnected.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisconnectedApplication {
    ///This field will map to the application ID that is returned from `/item/application/list`, or provided to the institution in an oauth redirect.
    pub application_id: String,
    ///The URL for the application's website
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application_url: Option<String>,
    ///A human-readable name of the application for display purposes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    ///A URL that links to the application logo image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    ///The name of the application
    pub name: String,
    ///A string provided by the connected app stating why they use their respective enabled products.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_for_access: Option<String>,
}
impl std::fmt::Display for DisconnectedApplication {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
