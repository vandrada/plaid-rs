use serde::{Serialize, Deserialize};
use super::{
    PlaidError, WalletPaymentScheme, WalletTransactionAmount,
    WalletTransactionCounterpartyInResponse, WalletTransactionFailureReason,
    WalletTransactionPayeeVerificationStatus, WalletTransactionRelation,
    WalletTransactionStatus,
};
///The transaction details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletTransaction {
    ///The amount and currency of a transaction
    pub amount: WalletTransactionAmount,
    ///An object representing the e-wallet transaction's counterparty
    pub counterparty: WalletTransactionCounterpartyInResponse,
    ///Timestamp when the transaction was created, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format.
    pub created_at: chrono::DateTime<chrono::Utc>,
    ///Errors are identified by `error_code` and categorized by `error_type`. Use these in preference to HTTP status codes to identify and handle specific errors. HTTP status codes are set and provide the broadest categorization of errors: 4xx codes are for developer- or user-related errors, and 5xx codes are for Plaid-related errors, and the status will be 2xx in non-error cases. An Item with a non-`null` error object will only be part of an API response when calling `/item/get` to view Item status. Otherwise, error fields will be `null` if no error has occurred; if an error has occurred, an error code will be returned instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<PlaidError>,
    /**The error code of a failed transaction. Error codes include:

`EXTERNAL_SYSTEM`: The transaction was declined by an external system.

`EXPIRED`: The transaction request has expired.

`CANCELLED`: The transaction request was rescinded.

`INVALID`: The transaction did not meet certain criteria, such as an inactive account or no valid counterparty, etc.

`ACCOUNT_INVALID`: The transaction could not be processed because the wallet account is invalid or inactive.

`AUTHENTICATION_FAILED`: The transaction could not be processed because authentication with the wallet provider failed.

`UNKNOWN`: The transaction was unsuccessful, but the exact cause is unknown.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure_reason: Option<WalletTransactionFailureReason>,
    ///The date and time of the last time the `status` was updated, in ISO 8601 format
    pub last_status_update: chrono::DateTime<chrono::Utc>,
    /**Result of payee verification check for EUR and GBP payouts. Payee verification checks whether the payee name provided matches the account holder name at the destination institution.

`FULL_MATCH`: The payee name fully matches the account holder.

`PARTIAL_MATCH`: The payee name partially matches the account holder.

`NO_MATCH`: The payee name does not match the account holder.

`ERROR`: An error occurred during payee verification.

`CHECK_NOT_POSSIBLE`: Payee verification could not be performed.

This field is only populated for applicable EUR and GBP payout transactions and will be `null` for other transaction types.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payee_verification_status: Option<WalletTransactionPayeeVerificationStatus>,
    ///The payment id that this transaction is associated with, if any. This is present only for transaction types `PIS_PAY_IN` and `REFUND`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_id: Option<String>,
    ///A reference for the transaction
    pub reference: String,
    ///A list of wallet transactions that this transaction is associated with, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub related_transactions: Option<Vec<WalletTransactionRelation>>,
    /**The payment scheme used to execute this transaction. This is present only for transaction types `PAYOUT` and `REFUND`.

`FASTER_PAYMENTS`: The standard payment scheme within the UK.

`SEPA_CREDIT_TRANSFER`: The standard payment to a beneficiary within the SEPA area.

`SEPA_CREDIT_TRANSFER_INSTANT`: Instant payment to a beneficiary within the SEPA area.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheme: Option<WalletPaymentScheme>,
    /**The status of the transaction.

`AUTHORISING`: The transaction is being processed for validation and compliance.

`INITIATED`: The transaction has been initiated and is currently being processed.

`EXECUTED`: The transaction has been successfully executed and is considered complete. This is only applicable for debit transactions.

`SETTLED`: The transaction has settled and funds are available for use. This is only applicable for credit transactions. A transaction will typically settle within seconds to several days, depending on which payment rail is used.

`FAILED`: The transaction failed to process successfully. This is a terminal status.

`BLOCKED`: The transaction has been blocked for violating compliance rules. This is a terminal status.*/
    pub status: WalletTransactionStatus,
    ///A unique ID identifying the transaction
    pub transaction_id: String,
    /**The type of the transaction. The supported transaction types that are returned are:
`BANK_TRANSFER:` a transaction which credits an e-wallet through an external bank transfer.

`PAYOUT:` a transaction which debits an e-wallet by disbursing funds to a counterparty.

`PIS_PAY_IN:` a payment which credits an e-wallet through Plaid's Payment Initiation Services (PIS) APIs. For more information see the [Payment Initiation endpoints](https://plaid.com/docs/api/products/payment-initiation/).

`REFUND:` a transaction which debits an e-wallet by refunding a previously initiated payment made through Plaid's [PIS APIs](https://plaid.com/docs/api/products/payment-initiation/).

`FUNDS_SWEEP`: an automated transaction which debits funds from an e-wallet to a designated client-owned account.

`RETURN`: an automated transaction where a debit transaction was reversed and money moved back to originating account.

`RECALL`: a transaction where the sending bank has requested the return of funds due to a fraud claim, technical error, or other issue associated with the payment.

`ACCOUNT_FUNDING`: an incoming transfer from an allowlisted account. Not automatically refunded.

`AUTO_REFUND`: an outgoing refund automatically initiated by Plaid in response to an unexpected `BANK_TRANSFER`.

`TRANSFER_OUT`: a transaction that debits an e-wallet and cannot be classified under another category, typically initiated by a non-Plaid flow due to technical errors, FPS timeouts, or other payment-related issues.*/
    #[serde(rename = "type")]
    pub type_: String,
    ///The ID of the e-wallet that this transaction is associated with.
    pub wallet_id: String,
}
impl std::fmt::Display for WalletTransaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
