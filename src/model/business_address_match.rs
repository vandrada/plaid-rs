use serde::{Serialize, Deserialize};
use super::{BusinessAddressValidation, MatchSummaryCode};
///How the submitted address matched data provider records, and how the provider validated it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessAddressMatch {
    /**An enum indicating the match type between data provided by user and data checked against an external data source.


`match` indicates that the provided input data was a strong match against external data.

`partial_match` indicates the data approximately matched against external data. For example, "Knope" vs. "Knope-Wyatt" for last name.

`no_match` indicates that Plaid was able to perform a check against an external data source and it did not match the provided input data.

`no_data` indicates that Plaid was unable to find external data to compare against the provided input data.

`no_input` indicates that Plaid was unable to perform a check because no information was provided for this field by the end user.*/
    pub summary: MatchSummaryCode,
    ///How the data provider standardized and validated the submitted address. `null` when the provider returned neither a validation level nor a standardized address. Only US addresses are validated, so this is always `null` when the submitted address is outside the US.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation: Option<BusinessAddressValidation>,
}
impl std::fmt::Display for BusinessAddressMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
