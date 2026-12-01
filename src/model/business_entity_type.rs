use serde::{Serialize, Deserialize};
///The legal structure or type of business entity
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BusinessEntityType {
    #[serde(rename = "sole_proprietorship")]
    SoleProprietorship,
    #[serde(rename = "general_partnership")]
    GeneralPartnership,
    #[serde(rename = "llc")]
    Llc,
    #[serde(rename = "llp")]
    Llp,
    #[serde(rename = "lllp")]
    Lllp,
    #[serde(rename = "lp")]
    Lp,
    #[serde(rename = "c_corporation")]
    CCorporation,
    #[serde(rename = "s_corporation")]
    SCorporation,
    #[serde(rename = "b_corporation")]
    BCorporation,
    #[serde(rename = "nonprofit")]
    Nonprofit,
    #[serde(rename = "cooperative")]
    Cooperative,
    #[serde(rename = "trust")]
    Trust,
    #[serde(rename = "professional_association")]
    ProfessionalAssociation,
    #[serde(rename = "professional_corporation")]
    ProfessionalCorporation,
    #[serde(rename = "trade_name")]
    TradeName,
    #[serde(rename = "bank")]
    Bank,
    #[serde(rename = "credit_union")]
    CreditUnion,
    #[serde(rename = "insurance")]
    Insurance,
    #[serde(rename = "other")]
    Other,
    #[serde(rename = "unknown")]
    Unknown,
}
