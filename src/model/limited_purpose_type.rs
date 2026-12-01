use serde::{Serialize, Deserialize};
///A specific use case for a limited purpose checking account. Limited purpose checking accounts will reject or return ACH transactions that aren't for eligible use cases. For example, a `RENT_MORTGAGE` limited purpose checking account will reject ACH transactions that are not specifically rent or mortgage payments, and an `AUTO_LOAN` account will reject ACH transactions that are not auto loan payments. A `GENERAL_PURPOSE` limited purpose checking account accepts any ACH transaction within the limit the institution allows for the account.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum LimitedPurposeType {
    #[serde(rename = "RENT_MORTGAGE")]
    RentMortgage,
    #[serde(rename = "AUTO_LOAN")]
    AutoLoan,
    #[serde(rename = "GENERAL_PURPOSE")]
    GeneralPurpose,
}
