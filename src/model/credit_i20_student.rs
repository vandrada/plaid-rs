use serde::{Serialize, Deserialize};
///An object representing the student named on a Form I-20.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreditI20Student {
    ///Given name of the student.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given_name: Option<String>,
    ///Name of the student as it appears on their passport.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passport_name: Option<String>,
    ///Preferred name of the student.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferred_name: Option<String>,
    ///End date of the program in ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program_end_date: Option<chrono::NaiveDate>,
    ///Start date of the program in ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program_start_date: Option<chrono::NaiveDate>,
    ///Name of the school issuing the Form I-20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub school_name: Option<String>,
    ///Surname or primary name of the student.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surname_primary_name: Option<String>,
}
impl std::fmt::Display for CreditI20Student {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
