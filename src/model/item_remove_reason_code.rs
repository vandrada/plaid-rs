use serde::{Serialize, Deserialize};
/**The reason for removing the Item

`FRAUD_FIRST_PARTY`: The end user who owns the connected bank account committed fraud

`FRAUD_FALSE_IDENTITY`: The end user created the connection using false identity information or stolen credentials

`FRAUD_ABUSE`: The end user is abusing the client's service or platform through their connected account

`FRAUD_OTHER`: Other fraud-related reasons involving the end user not covered by the specific fraud categories

`CONNECTION_IS_NON_FUNCTIONAL`: The connection to the end user's financial institution is broken and cannot be restored

`OTHER`: Any other reason for removing the connection not covered by the above categories*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ItemRemoveReasonCode {
    #[serde(rename = "FRAUD_FIRST_PARTY")]
    FraudFirstParty,
    #[serde(rename = "FRAUD_FALSE_IDENTITY")]
    FraudFalseIdentity,
    #[serde(rename = "FRAUD_ABUSE")]
    FraudAbuse,
    #[serde(rename = "FRAUD_OTHER")]
    FraudOther,
    #[serde(rename = "CONNECTION_IS_NON_FUNCTIONAL")]
    ConnectionIsNonFunctional,
    #[serde(rename = "OTHER")]
    Other,
}
