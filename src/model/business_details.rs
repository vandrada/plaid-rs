use serde::{Serialize, Deserialize};
use super::{
    BusinessDetailAddress, BusinessDetailOfficer, BusinessEmailAddress,
    BusinessEntityType, BusinessIndustry, BusinessPhoneNumber, BusinessRegistration,
    BusinessSecRegistration, BusinessWebsite,
};
///The business the data provider matched, and the records it holds for it. When there is no business search result, for example when only industry classification ran, every scalar is `null` and every list is empty. `incorporation_date` is the date the business was incorporated, or `null` when not available.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessDetails {
    ///Addresses the data provider attributes to the business. Addresses listed on a registration are under `registrations` instead.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub addresses: Vec<BusinessDetailAddress>,
    ///Other names the data provider holds for the business.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternative_names: Vec<String>,
    ///Email addresses the data provider holds for the business.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub email_addresses: Vec<BusinessEmailAddress>,
    ///The legal structure or type of business entity
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<BusinessEntityType>,
    ///A date in the format YYYY-MM-DD (RFC 3339 Section 5.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incorporation_date: Option<chrono::NaiveDate>,
    ///The US state the business was incorporated in, as a subdivision code such as `IN`. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incorporation_jurisdiction: Option<String>,
    ///Industry classifications for the business.
    pub industry: BusinessIndustry,
    ///The name of the business, as the data provider reported it. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    ///Officers the data provider attributes to the business. Officers listed on a registration are under `registrations` instead.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub officers: Vec<BusinessDetailOfficer>,
    ///Phone numbers the data provider holds for the business.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phone_numbers: Vec<BusinessPhoneNumber>,
    ///The business's state registrations, as the data provider reported them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub registrations: Vec<BusinessRegistration>,
    ///SEC EDGAR registrations the data provider linked to the business.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sec_registrations: Vec<BusinessSecRegistration>,
    ///The business's website, as the data provider reported it. Holds at most one entry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub websites: Vec<BusinessWebsite>,
}
impl std::fmt::Display for BusinessDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
