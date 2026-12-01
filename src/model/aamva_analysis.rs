use serde::{Serialize, Deserialize};
use super::{AamvaDetailedMatchResult, AamvaMatchResult};
/**Analyzed AAMVA data for the associated hit.

Note: This field is only available for U.S. driver's licenses issued by participating states.*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AamvaAnalysis {
    /**The outcome of checking the particular field against state databases.


`match` - The field is an exact match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub city: AamvaMatchResult,
    /**The outcome of checking the particular field against state databases.


`match` - The field is an exact match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub date_of_birth: AamvaMatchResult,
    /**The outcome of checking the particular field against state databases.


`match` - The field is an exact match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub eye_color: AamvaMatchResult,
    /**The outcome of checking the associated hit against state databases.


`match` - The field is an exact match with the state database.

`partial_match` - The field is a partial match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub first_name: AamvaDetailedMatchResult,
    /**The outcome of checking the particular field against state databases.


`match` - The field is an exact match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub gender: AamvaMatchResult,
    /**The outcome of checking the particular field against state databases.


`match` - The field is an exact match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub height: AamvaMatchResult,
    /**The outcome of checking the particular field against state databases.


`match` - The field is an exact match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub id_expiration_date: AamvaMatchResult,
    /**The outcome of checking the particular field against state databases.


`match` - The field is an exact match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub id_issue_date: AamvaMatchResult,
    /**The outcome of checking the particular field against state databases.


`match` - The field is an exact match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub id_number: AamvaMatchResult,
    ///The overall outcome of checking the associated hit against the issuing state database.
    pub is_verified: bool,
    /**The outcome of checking the associated hit against state databases.


`match` - The field is an exact match with the state database.

`partial_match` - The field is a partial match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub last_name: AamvaDetailedMatchResult,
    /**The outcome of checking the associated hit against state databases.


`match` - The field is an exact match with the state database.

`partial_match` - The field is a partial match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub middle_name: AamvaDetailedMatchResult,
    /**The outcome of checking the associated hit against state databases.


`match` - The field is an exact match with the state database.

`partial_match` - The field is a partial match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub postal_code: AamvaDetailedMatchResult,
    /**The outcome of checking the associated hit against state databases.


`match` - The field is an exact match with the state database.

`partial_match` - The field is a partial match with the state database.

`no_match` - The field is not an exact match with the state database.

`no_data` - The field was unable to be checked against state databases.*/
    pub street: AamvaDetailedMatchResult,
}
impl std::fmt::Display for AamvaAnalysis {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
