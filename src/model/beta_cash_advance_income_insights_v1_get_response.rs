use serde::{Serialize, Deserialize};
use super::CashAdvanceIncomeStream;
///BetaCashAdvanceIncomeInsightsV1GetResponse defines the response schema for `/beta/cash_advance/income_insights/v1/get`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BetaCashAdvanceIncomeInsightsV1GetResponse {
    ///The user's top income streams, ranked by historical net monthly income. Contains at most three streams, and is empty if the user has no income.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub income_streams: Vec<CashAdvanceIncomeStream>,
    ///The ISO-4217 currency code of `next_payment_amount`. Always `USD` when `next_payment_amount` is set, and `null` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The historical net monthly income of the highest-ranked income stream. `null` if the user has no income streams.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_payment_amount: Option<f64>,
    ///The next payment date of the highest-ranked income stream, in ISO 8601 format (YYYY-MM-DD). `null` if the user has no income streams.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_payment_date: Option<chrono::NaiveDate>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for BetaCashAdvanceIncomeInsightsV1GetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
