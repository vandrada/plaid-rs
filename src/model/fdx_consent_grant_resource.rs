use serde::{Serialize, Deserialize};
use super::{FdxConsentResourceType, FdxDataCluster};
///One permissioned resource on a consent grant.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FdxConsentGrantResource {
    ///Names of clusters of data elements permissioned.
    #[serde(rename = "dataClusters")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub data_clusters: Vec<FdxDataCluster>,
    ///Identifier of the resource permissioned.
    #[serde(rename = "resourceId")]
    pub resource_id: String,
    ///Type of resource permissioned on a consent grant.
    #[serde(rename = "resourceType")]
    pub resource_type: FdxConsentResourceType,
}
impl std::fmt::Display for FdxConsentGrantResource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
