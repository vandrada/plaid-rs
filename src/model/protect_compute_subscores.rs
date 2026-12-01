use serde::{Serialize, Deserialize};
///Per-bucket subscores returned alongside the overall Trust Index score. For cash-advance models, each key maps to an amount-bucket subscore (0-100); higher values indicate lower fraud risk. Only buckets that were scored are included in the response.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectComputeSubscores {
    ///Subscore for cash advance amounts in the range $0-$25.
    #[serde(rename = "cash_advance_bucket_0_25")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_advance_bucket0_25: Option<i64>,
    ///Subscore for cash advance amounts in the range $100-$200.
    #[serde(rename = "cash_advance_bucket_100_200")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_advance_bucket100_200: Option<i64>,
    ///Subscore for cash advance amounts in the range $200-$300.
    #[serde(rename = "cash_advance_bucket_200_300")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_advance_bucket200_300: Option<i64>,
    ///Subscore for cash advance amounts in the range $25-$50.
    #[serde(rename = "cash_advance_bucket_25_50")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_advance_bucket25_50: Option<i64>,
    ///Subscore for cash advance amounts in the range $300-$400.
    #[serde(rename = "cash_advance_bucket_300_400")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_advance_bucket300_400: Option<i64>,
    ///Subscore for cash advance amounts in the range $400-$500.
    #[serde(rename = "cash_advance_bucket_400_500")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_advance_bucket400_500: Option<i64>,
    ///Subscore for cash advance amounts in the range $50-$100.
    #[serde(rename = "cash_advance_bucket_50_100")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_advance_bucket50_100: Option<i64>,
}
impl std::fmt::Display for ProtectComputeSubscores {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
