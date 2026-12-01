use serde::{Serialize, Deserialize};
///A broad categorization of the error. Safe for programmatic use.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum PlaidErrorType {
    #[serde(rename = "INVALID_REQUEST")]
    InvalidRequest,
    #[serde(rename = "INVALID_RESULT")]
    InvalidResult,
    #[serde(rename = "INVALID_INPUT")]
    InvalidInput,
    #[serde(rename = "INSTITUTION_ERROR")]
    InstitutionError,
    #[serde(rename = "RATE_LIMIT_EXCEEDED")]
    RateLimitExceeded,
    #[serde(rename = "API_ERROR")]
    ApiError,
    #[serde(rename = "ITEM_ERROR")]
    ItemError,
    #[serde(rename = "ASSET_REPORT_ERROR")]
    AssetReportError,
    #[serde(rename = "BASE_REPORT_ERROR")]
    BaseReportError,
    #[serde(rename = "RECAPTCHA_ERROR")]
    RecaptchaError,
    #[serde(rename = "OAUTH_ERROR")]
    OauthError,
    #[serde(rename = "PAYMENT_ERROR")]
    PaymentError,
    #[serde(rename = "BANK_TRANSFER_ERROR")]
    BankTransferError,
    #[serde(rename = "INCOME_VERIFICATION_ERROR")]
    IncomeVerificationError,
    #[serde(rename = "MICRODEPOSITS_ERROR")]
    MicrodepositsError,
    #[serde(rename = "SANDBOX_ERROR")]
    SandboxError,
    #[serde(rename = "PARTNER_ERROR")]
    PartnerError,
    #[serde(rename = "SIGNAL_ERROR")]
    SignalError,
    #[serde(rename = "TRANSACTIONS_ERROR")]
    TransactionsError,
    #[serde(rename = "TRANSACTION_ERROR")]
    TransactionError,
    #[serde(rename = "TRANSFER_ERROR")]
    TransferError,
    #[serde(rename = "CHECK_REPORT_ERROR")]
    CheckReportError,
    #[serde(rename = "CONSUMER_REPORT_ERROR")]
    ConsumerReportError,
    #[serde(rename = "USER_ERROR")]
    UserError,
    #[serde(rename = "IDEMPOTENCY_ERROR")]
    IdempotencyError,
    #[serde(rename = "ASSETS_ERROR")]
    AssetsError,
    #[serde(rename = "CRA_MONITORING_ERROR")]
    CraMonitoringError,
    #[serde(rename = "CREDIT_PROFILE_REPORT_ERROR")]
    CreditProfileReportError,
    #[serde(rename = "ENCOMPASS_ERROR")]
    EncompassError,
    #[serde(rename = "ENRICH_ERROR")]
    EnrichError,
    #[serde(rename = "FRAUD_INSIGHTS_ERROR")]
    FraudInsightsError,
    #[serde(rename = "FREDDIE_MAC_ERROR")]
    FreddieMacError,
    #[serde(rename = "LINK_DELIVERY_ERROR")]
    LinkDeliveryError,
    #[serde(rename = "PROFILE_ERROR")]
    ProfileError,
    #[serde(rename = "RECURRING_TRANSACTIONS_ERROR")]
    RecurringTransactionsError,
    #[serde(rename = "STATEMENTS_ERROR")]
    StatementsError,
    #[serde(rename = "TRANSFER_RECURRING_ERROR")]
    TransferRecurringError,
    #[serde(rename = "TRANSFER_REFUND_ERROR")]
    TransferRefundError,
    #[serde(rename = "CRA_REPORT_ERROR")]
    CraReportError,
    #[serde(rename = "CRA_PARTNER_INSIGHTS_ERROR")]
    CraPartnerInsightsError,
}
