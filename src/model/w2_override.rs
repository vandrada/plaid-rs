use serde::{Serialize, Deserialize};
use super::{
    PaystubOverrideEmployee, PaystubOverrideEmployer, W2Box12Override,
    W2StateAndLocalWagesOverride,
};
///W2 is an object that represents income data taken from a W2 tax document.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct W2Override {
    ///Allocated tips.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allocated_tips: Option<f64>,
    #[serde(rename = "box_12")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub box12: Option<Vec<W2Box12Override>>,
    ///Contents from box 9 on the W2.
    #[serde(rename = "box_9")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub box9: Option<String>,
    ///Dependent care benefits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dependent_care_benefits: Option<f64>,
    ///The employee on the paystub.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employee: Option<PaystubOverrideEmployee>,
    ///The employer on the paystub.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employer: Option<PaystubOverrideEmployer>,
    ///An employer identification number or EIN.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employer_id_number: Option<String>,
    ///Federal income tax withheld for the tax year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub federal_income_tax_withheld: Option<f64>,
    ///Medicare tax withheld for the tax year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub medicare_tax_withheld: Option<f64>,
    ///Wages and tips from medicare.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub medicare_wages_and_tips: Option<f64>,
    ///Nonqualified plans.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nonqualified_plans: Option<f64>,
    ///Other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
    ///Retirement plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retirement_plan: Option<bool>,
    ///Social Security tax withheld for the tax year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub social_security_tax_withheld: Option<f64>,
    ///Tips from Social Security.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub social_security_tips: Option<f64>,
    ///Wages from Social Security.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub social_security_wages: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_and_local_wages: Option<Vec<W2StateAndLocalWagesOverride>>,
    ///Statutory employee.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statutory_employee: Option<bool>,
    ///The tax year of the W2 document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_year: Option<i64>,
    ///Third party sick pay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub third_party_sick_pay: Option<bool>,
    ///Wages from tips and other compensation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wages_tips_other_comp: Option<f64>,
}
impl std::fmt::Display for W2Override {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
