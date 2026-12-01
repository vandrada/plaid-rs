use serde::{Serialize, Deserialize};
///Metadata about the CRA Credit Profile Report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCreditProfileReportMetadata {
    ///The total number of accounts in the report.
    pub account_count: i64,
    ///The number of credit accounts in the report.
    pub credit_account_type_count: i64,
    ///The number of depository accounts in the report.
    pub depository_account_type_count: i64,
    ///The time when the report was generated.
    pub generated_at: chrono::DateTime<chrono::Utc>,
    ///The institution IDs associated with the report.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub institution_ids: Vec<String>,
    ///The number of investment accounts in the report.
    pub investment_account_type_count: i64,
    ///The number of items used to calculate the report.
    pub item_count: i64,
    ///The date of the most recent transaction in the report.
    pub most_recent_transaction_date: chrono::NaiveDate,
    ///The number of accounts with multiple owners in the report.
    pub multiple_owner_account_count: i64,
    ///The date of the oldest transaction in the report.
    pub oldest_transaction_date: chrono::NaiveDate,
    ///The number of accounts that are neither depository, credit, nor investment.
    pub other_account_type_count: i64,
    ///The number of primary accounts in the report.
    pub primary_account_count: i64,
}
impl std::fmt::Display for CraCreditProfileReportMetadata {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
