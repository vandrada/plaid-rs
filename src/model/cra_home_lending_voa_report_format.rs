use serde::{Serialize, Deserialize};
/**The Home Lending VOA report format.

`VOA`: A Verification of Assets report that includes balances, historical balances, owners, transaction history, and report-level attributes.
`EMPLOYMENT_REFRESH`: An Employment Refresh report that contains only deposit transactions and basic account information.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraHomeLendingVoaReportFormat {
    #[serde(rename = "VOA")]
    Voa,
    #[serde(rename = "EMPLOYMENT_REFRESH")]
    EmploymentRefresh,
}
