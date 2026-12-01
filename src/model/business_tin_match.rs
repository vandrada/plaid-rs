use serde::{Serialize, Deserialize};
use super::{BusinessTinType, MatchSummaryCode};
///How the submitted TIN matched IRS records.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessTinMatch {
    /**An enum indicating the match type between data provided by user and data checked against an external data source.


`match` indicates that the provided input data was a strong match against external data.

`partial_match` indicates the data approximately matched against external data. For example, "Knope" vs. "Knope-Wyatt" for last name.

`no_match` indicates that Plaid was able to perform a check against an external data source and it did not match the provided input data.

`no_data` indicates that Plaid was unable to find external data to compare against the provided input data.

`no_input` indicates that Plaid was unable to perform a check because no information was provided for this field by the end user.*/
    pub summary: MatchSummaryCode,
    ///The kind of TIN the IRS reported. `unknown` means the IRS did not say which kind it is. `null` when no TIN was submitted (`summary` is `no_input`) or the IRS did not report a type, as when the check could not run (`summary` is `no_data`). A non-null `tin_type` does not mean the TIN matched; read `summary` for that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tin_type: Option<BusinessTinType>,
}
impl std::fmt::Display for BusinessTinMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
