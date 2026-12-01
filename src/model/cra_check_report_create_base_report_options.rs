use serde::{Serialize, Deserialize};
use super::{
    BaseReportVersion, CraCheckReportGseOptions, CraCheckReportHomeLendingReportOptions,
};
///Defines configuration options to generate a Base Report
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCheckReportCreateBaseReportOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_report_version: Option<BaseReportVersion>,
    ///Client-generated identifier, which can be used by lenders to track loan applications. This field is deprecated. Use the `client_report_id` field at the top level of the request instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_report_id: Option<String>,
    /**When set to `true`, this option excludes account transaction records from the Base Report before it is stored. In the `/cra/check_report/base_report/get` response, each account's `transactions` field remains present as an empty array. This option does not affect insight calculations.

Omitting this option or setting it to `null` or `false` preserves existing behavior. These values do not override any client configuration that excludes transactions.

Requests with `exclude_transactions` set to `true` are rejected with an `INVALID_FIELD` error if they also request GSE or Home Lending reports. A Base Report created with this option set to `true` cannot be used to generate those reports later.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclude_transactions: Option<bool>,
    ///Specifies options for creating reports that can be shared with GSEs for mortgage verification.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gse_options: Option<CraCheckReportGseOptions>,
    ///Options for configuring Home Lending Report (Verification Report) generation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_lending_report_options: Option<CraCheckReportHomeLendingReportOptions>,
    ///Indicates that the report must include identity information. If identity information is not available, the report will fail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub require_identity: Option<bool>,
}
impl std::fmt::Display for CraCheckReportCreateBaseReportOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
