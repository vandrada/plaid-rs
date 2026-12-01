use serde::{Serialize, Deserialize};
use super::PrismVersionsDeprecated;
///Deprecated, specify `partner_insights.prism_versions` instead.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCheckReportPartnerInsightsGetOptions {
    ///Deprecated, use `partner_insights.prism_versions` instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prism_versions: Option<PrismVersionsDeprecated>,
}
impl std::fmt::Display for CraCheckReportPartnerInsightsGetOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
