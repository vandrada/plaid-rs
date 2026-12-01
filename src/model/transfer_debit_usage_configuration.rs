use serde::{Serialize, Deserialize};
use super::{AchClass, OriginatorExpectedTransferFrequency};
///Specifies the originator's expected usage of debits. For all dollar amounts, use a decimal string with two digits of precision e.g. "10.00". This field is required if the originator is expected to process debit transfers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferDebitUsageConfiguration {
    ///The originator's expected average amount per debit.
    pub expected_average_amount: String,
    ///The originator's expected transfer frequency.
    pub expected_frequency: OriginatorExpectedTransferFrequency,
    ///The originator's expected highest amount for a single debit transfer.
    pub expected_highest_amount: String,
    ///The originator's monthly expected ACH debit processing amount for the next 6-12 months.
    pub expected_monthly_amount: String,
    /**Specifies the expected use cases for the originator's debit transfers. This should be a list that contains one or more of the following codes:

`"ccd"` - Corporate Credit or Debit - fund transfer between two corporate bank accounts

`"ppd"` - Prearranged Payment or Deposit - The transfer is part of a pre-existing relationship with a consumer. Authorization was obtained in writing either in person or via an electronic document signing, e.g. Docusign, by the consumer. Can be used for credits or debits.

`"web"` - Internet-Initiated Entry. The transfer debits a consumer's bank account. Authorization from the consumer is obtained over the Internet (e.g. a web or mobile application). Can be used for single debits or recurring debits.

`"tel"` - Telephone-Initiated Entry. The transfer debits a consumer. Debit authorization has been received orally over the telephone via a recorded call.*/
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sec_codes: Vec<AchClass>,
}
impl std::fmt::Display for TransferDebitUsageConfiguration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
