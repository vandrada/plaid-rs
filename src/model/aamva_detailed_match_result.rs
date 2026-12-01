use serde::{Serialize, Deserialize};
/**The outcome of checking the associated hit against state databases.


`match` - The field is an exact match with the state database.

`partial_match` - The field is a partial match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum AamvaDetailedMatchResult {
    #[serde(rename = "match")]
    Match,
    #[serde(rename = "partial_match")]
    PartialMatch,
    #[serde(rename = "no_match")]
    NoMatch,
    #[serde(rename = "no_data")]
    NoData,
}
