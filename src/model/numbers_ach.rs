use serde::{Serialize, Deserialize};
///Identifying information for transferring money to or from a US account via ACH or wire transfer.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NumbersAch {
    /**The ACH account number for the account. May be `null` for some non-depository accounts, but is never `null` for depository accounts.

At certain institutions, including Chase, PNC, and US Bank, you will receive a "tokenized" account number, which is not the user's actual account number. For important details on how this may impact your integration and on how to avoid fraud, user confusion, and ACH returns, see [Tokenized account numbers](https://plaid.com/docs/auth/#tokenized-account-numbers).*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    ///The Plaid account ID associated with the account numbers
    pub account_id: String,
    ///Whether the account supports ACH transfers into the account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_transfer_in: Option<bool>,
    ///Whether the account supports ACH transfers out of the account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_transfer_out: Option<bool>,
    ///Indicates whether the account number is tokenized by the institution. For important details on how tokenized account numbers may impact your integration, see [Tokenized account numbers](https://plaid.com/docs/auth/#tokenized-account-numbers).
    pub is_tokenized_account_number: bool,
    ///The ACH routing number for the account. May be `null` for some non-depository accounts, but is never `null` for depository accounts. For more information, see [Tokenized account numbers](https://plaid.com/docs/auth/#tokenized-account-numbers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routing: Option<String>,
    ///The wire transfer routing number for the account. This field is only populated if the institution is known to use a separate wire transfer routing number. Many institutions do not have a separate wire routing number and use the ACH routing number for wires instead. It is recommended to have the end user manually confirm their wire routing number before sending any wires to their account, especially if this field is `null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wire_routing: Option<String>,
}
impl std::fmt::Display for NumbersAch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
