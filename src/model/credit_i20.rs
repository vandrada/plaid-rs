use serde::{Serialize, Deserialize};
use super::{CreditDocumentMetadata, CreditI20Student};
///An object representing an end user's Form I-20 US immigration student document.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreditI20 {
    ///An identifier of the document referenced by the document metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    ///Object representing metadata pertaining to the document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_metadata: Option<CreditDocumentMetadata>,
    ///Number of months the estimated average costs cover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_average_costs_period_months: Option<i64>,
    ///Estimated total average costs for the program period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_average_costs_total: Option<f64>,
    ///Estimated average living expenses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_average_living_expenses: Option<f64>,
    ///Amount of funds from another source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub funds_from_another_source: Option<f64>,
    ///Amount of funds provided by the issuing school.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub funds_from_this_school: Option<f64>,
    ///Amount of funds from on-campus employment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_campus_employment: Option<f64>,
    ///Amount of the student's personal funds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_funds: Option<f64>,
    ///An object representing the student named on a Form I-20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub student: Option<CreditI20Student>,
    ///Number of months the student's funding covers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub students_funding_period_months: Option<i64>,
    ///Total amount of funds available to the student.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub students_funding_total: Option<f64>,
}
impl std::fmt::Display for CreditI20 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
