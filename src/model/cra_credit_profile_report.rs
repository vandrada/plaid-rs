use serde::{Serialize, Deserialize};
use super::{
    CraCreditProfileCashflowAttributesSchema, CraCreditProfileInquiryType,
    CraCreditProfileLendScore, CraCreditProfileNetworkInsightsSchema,
    CraCreditProfileReportMetadata,
};
///Contains data for the CRA Credit Profile Report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCreditProfileReport {
    ///A map of cash flow attributes, where the key is a string, and the value is a string, float, int, or boolean. The specific list of attributes will depend on the cash flow attributes version used. For a full list of all ~2,000 attributes, contact your account manager.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cashflow_insights_attributes: Option<CraCreditProfileCashflowAttributesSchema>,
    ///Client-generated identifier, which can be used by lenders to track loan applications.
    pub client_report_id: String,
    ///The time when the report was retrieved.
    pub date_retrieved: chrono::DateTime<chrono::Utc>,
    ///The inquiry type of credit profile report.
    pub inquiry_type: CraCreditProfileInquiryType,
    ///The LendScore results for the credit profile report.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lend_scores: Vec<CraCreditProfileLendScore>,
    ///Metadata about the CRA Credit Profile Report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<CraCreditProfileReportMetadata>,
    ///A map of network attributes, where the key is a string, and the value is a float, int, or boolean. For a full list of attributes, contact your account manager.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network_insights_attributes: Option<CraCreditProfileNetworkInsightsSchema>,
}
impl std::fmt::Display for CraCreditProfileReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
