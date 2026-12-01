use serde::{Serialize, Deserialize};
/**Indicates whether the provided name matches the email address according to the KYC name-matches-email inference result if known.

`match` - "The email's name identifiers match the user's name."

`partial_match` - "The email's name identifiers partially match the user's name."

`no_match` - "The email's name identifiers do not match the user's name."

`indeterminate` - "The email does not contain any name identifiers, and a match could not be determined."

`no_input` - "The user's profile does not contain the required user inputs to determine a match."

`no_data` - "Field could not be verified against available sources."*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum RiskCheckEmailName {
    #[serde(rename = "no_input")]
    NoInput,
    #[serde(rename = "indeterminate")]
    Indeterminate,
    #[serde(rename = "no_match")]
    NoMatch,
    #[serde(rename = "partial_match")]
    PartialMatch,
    #[serde(rename = "match")]
    Match,
    #[serde(rename = "no_data")]
    NoData,
}
