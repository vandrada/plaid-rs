use serde::{Serialize, Deserialize};
/**Whether the counterparty is a personal or a business account holder. Payee verification schemes match a different set of identifiers for a natural person and a legal entity.

`personal`: the counterparty is an individual.

`business`: the counterparty is a company.

If this is omitted, a payee verification check on a GBP payout returns `CHECK_NOT_POSSIBLE`. Accepted on `/wallet/transaction/execute` and not returned on read endpoints.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum WalletTransactionCounterpartyHolderCategory {
    #[serde(rename = "personal")]
    Personal,
    #[serde(rename = "business")]
    Business,
}
