use serde::{Serialize, Deserialize};
use super::{CraReportDecisionStage, CraReportProduct};
///Specifies the report parameters for Plaid Check products, mirroring the parameters accepted on `/cra/report/create`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkTokenCreateRequestCraReportParameter {
    ///Client-generated identifier, which can be used by lenders to track loan applications.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_report_id: Option<String>,
    ///The number of days of history to include in Plaid Check products. Maximum is 731. If a value lower than 180 is provided, a minimum of 180 days of history will be requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_requested: Option<i64>,
    ///The minimum number of days of data required for the report to be successfully generated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_required: Option<i64>,
    /**The stage in the credit or other eligibility decisioning lifecycle for which a given report will be utilized.

Allowable permissible purposes for `PREQUALIFICATION`:

- `WRITTEN_INSTRUCTION_PREQUALIFICATION`

Allowable permissible purposes for `DECISIONING`:

- `ELIGIBILITY_FOR_GOVT_BENEFITS`
- `EXTENSION_OF_CREDIT`
- `INSURANCE_UNDERWRITING`
- `LEGITIMATE_BUSINESS_NEED_OTHER`
- `LEGITIMATE_BUSINESS_NEED_TENANT_SCREENING`
- `WRITTEN_INSTRUCTION_OTHER`

If an incompatible `decision_stage` and `consumer_report_permissible_purpose` pairing is requested, an `INVALID_FIELD` error is returned. If your client isn't yet enabled for a given `decision_stage` on a product, a `DECISION_STAGE_NOT_ENABLED` error is returned instead (contact your Plaid account manager to enable it).*/
    pub decision_stage: CraReportDecisionStage,
    ///Indicates that identity match results should be included for all products in the report that contain identity information. Defaults to `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_identity_match: Option<bool>,
    ///Indicates that investment data should be extracted from the linked account(s).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_investments: Option<bool>,
    ///The Plaid Check products, versions, and options to generate for the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<CraReportProduct>>,
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub scope: serde_json::Value,
}
impl std::fmt::Display for LinkTokenCreateRequestCraReportParameter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
