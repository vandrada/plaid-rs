use serde::{Serialize, Deserialize};
/**A list of add-ons that can be included in the PDF.

`cra_income_insights`: Include Income Insights report in the PDF.

`cra_partner_insights`: Include Partner Insights report in the PDF.

`cra_lend_score`: Include LendScore report in the PDF.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraPdfAddOns {
    #[serde(rename = "cra_income_insights")]
    CraIncomeInsights,
    #[serde(rename = "cra_partner_insights")]
    CraPartnerInsights,
    #[serde(rename = "cra_lend_score")]
    CraLendScore,
}
