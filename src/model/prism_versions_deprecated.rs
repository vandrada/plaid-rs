use serde::{Serialize, Deserialize};
use super::{
    PrismCashScoreVersion, PrismDetectVersion, PrismExtendVersion,
    PrismFirstDetectVersion, PrismInsightsVersion,
};
///Deprecated, use `partner_insights.prism_versions` instead.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PrismVersionsDeprecated {
    ///The version of Prism CashScore. If `prism_versions` is omitted entirely, your client's configured default Prism version is used (v3 if none is configured). If other Prism versions are specified but this one is not, this product is not generated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cashscore: Option<PrismCashScoreVersion>,
    ///The version of Prism Detect
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detect: Option<PrismDetectVersion>,
    ///The version of Prism Extend
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extend: Option<PrismExtendVersion>,
    ///The version of Prism FirstDetect. If `prism_versions` is omitted entirely, FirstDetect v3 is generated when your client's configured default Prism version is v3 or no default is configured; it is not generated if the default is v4 or v4.1. If other Prism versions are specified but this one is not, this product is not generated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub firstdetect: Option<PrismFirstDetectVersion>,
    ///The version of Prism Insights. If `prism_versions` is omitted entirely, your client's configured default Prism version is used (v3 if none is configured). If other Prism versions are specified but this one is not, this product is not generated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub insights: Option<PrismInsightsVersion>,
}
impl std::fmt::Display for PrismVersionsDeprecated {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
