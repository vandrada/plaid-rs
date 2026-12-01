use serde::{Serialize, Deserialize};
use super::{CraReportDecisionStage, CraReportGetResponseProduct, CraReportScope};
///The Consumer Report returned by `/cra/report/get`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportGetReport {
    ///Client-generated identifier, which can be used by lenders to track loan applications.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_report_id: Option<String>,
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub consumer_report_permissible_purpose: serde_json::Value,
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
    ///Per-product report data. Each entry corresponds to one requested product.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub products: Vec<CraReportGetResponseProduct>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_id: Option<serde_json::Value>,
    ///The date and time the report was retrieved.
    pub retrieved_time: chrono::DateTime<chrono::Utc>,
    ///Determines whose items are used. `PLAID_NETWORK` (default) uses the Plaid Network view of the user's profile. `CLIENT_USER` uses only the items linked by this client.
    pub scope: CraReportScope,
}
impl std::fmt::Display for CraReportGetReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
