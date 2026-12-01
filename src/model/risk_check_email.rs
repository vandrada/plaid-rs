use serde::{Serialize, Deserialize};
use super::{
    RiskCheckEmailDomainIsCustom, RiskCheckEmailDomainIsDisposable,
    RiskCheckEmailDomainIsFreeProvider, RiskCheckEmailIncludesDateOfBirth,
    RiskCheckEmailIsDeliverableStatus, RiskCheckEmailIsEdu, RiskCheckEmailName,
    RiskCheckEmailTopLevelDomainIsSuspicious, RiskCheckLinkedService, RiskLevel,
};
///Result summary object specifying values for `email` attributes of risk check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskCheckEmail {
    ///Count of all known breaches of this email address if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breach_count: Option<i64>,
    ///Indicates whether the email address domain is custom if known, i.e. a company domain and not free or disposable.
    pub domain_is_custom: RiskCheckEmailDomainIsCustom,
    ///Indicates whether the email domain is listed as disposable if known. Disposable domains are often used to create email addresses that are part of a fake set of user details.
    pub domain_is_disposable: RiskCheckEmailDomainIsDisposable,
    ///Indicates whether the email address domain is a free provider such as Gmail or Hotmail if known.
    pub domain_is_free_provider: RiskCheckEmailDomainIsFreeProvider,
    ///A date in the format YYYY-MM-DD (RFC 3339 Section 5.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain_registered_at: Option<chrono::NaiveDate>,
    ///List of factors, when available, that contribute towards the risk level of the given risk check type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub factors: Option<Vec<String>>,
    ///A date in the format YYYY-MM-DD (RFC 3339 Section 5.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_breached_at: Option<chrono::NaiveDate>,
    ///Indicates whether the email address includes the date of birth or year of birth if known.
    pub includes_date_of_birth: RiskCheckEmailIncludesDateOfBirth,
    ///SMTP-MX check to confirm the email address exists if known.
    pub is_deliverable: RiskCheckEmailIsDeliverableStatus,
    ///Indicates whether the email address domain is an educational institution domain if known.
    pub is_edu: RiskCheckEmailIsEdu,
    ///A date in the format YYYY-MM-DD (RFC 3339 Section 5.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_breached_at: Option<chrono::NaiveDate>,
    ///A list of online services where this email address has been detected to have accounts or other activity.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linked_services: Vec<RiskCheckLinkedService>,
    /**Indicates whether the provided name matches the email address according to the KYC name-matches-email inference result if known.

`match` - "The email's name identifiers match the user's name."

`partial_match` - "The email's name identifiers partially match the user's name."

`no_match` - "The email's name identifiers do not match the user's name."

`indeterminate` - "The email does not contain any name identifiers, and a match could not be determined."

`no_input` - "The user's profile does not contain the required user inputs to determine a match."

`no_data` - "Field could not be verified against available sources."*/
    pub name: RiskCheckEmailName,
    ///Risk level for the given risk check type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk_level: Option<RiskLevel>,
    ///Indicates whether the email address top level domain, which is the last part of the domain, is fraudulent or risky if known. In most cases, a suspicious top level domain is also associated with a disposable or high-risk domain.
    pub top_level_domain_is_suspicious: RiskCheckEmailTopLevelDomainIsSuspicious,
}
impl std::fmt::Display for RiskCheckEmail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
