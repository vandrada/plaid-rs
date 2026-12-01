use serde::{Serialize, Deserialize};
use super::{
    ProtectBankAccount, ProtectIncidentEventResponse, ProtectReportConfidence,
    ProtectReportSource, ProtectReportType,
};
///A Protect report associated with a user. Contains details about documented incidents, which may include fraud, investigation outcomes, or other risk events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectReport {
    ///ACH return code if the report type is `ACH_RETURN` (e.g. `R01`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ach_return_code: Option<String>,
    ///Bank account information associated with the incident.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bank_account: Option<ProtectBankAccount>,
    ///The timestamp when the report was created, in ISO 8601 format (e.g., '2020-07-24T03:26:02Z').
    pub created_at: chrono::DateTime<chrono::Utc>,
    ///Details about the incident event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incident_event: Option<ProtectIncidentEventResponse>,
    ///Additional context or details about the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /**The confidence level of the incident report.
`CONFIRMED` indicates the incident has been verified and definitively occurred.

`SUSPECTED` indicates the incident is believed to have occurred but has not been fully verified.*/
    pub report_confidence: ProtectReportConfidence,
    ///A unique identifier representing the submitted report.
    pub report_id: String,
    /**The source that identified or reported the incident.

`INTERNAL_REVIEW` - Incident was identified through internal fraud investigations or review processes.

`USER_SELF_REPORTED` - Incident was reported directly by the affected user.

`BANK_FEEDBACK` - Incident was identified through bank feedback, including ACH returns and connection revocations.

`NETWORK_FEEDBACK` - Incident was identified through card network alerts or chargebacks.

`AUTOMATED_SYSTEM` - Incident was detected by automated systems such as fraud models or rule engines.

`THIRD_PARTY_ALERT` - Incident was identified through external vendor or consortium alerts.

`OTHER` - Incident was identified through a source not covered by other categories.*/
    pub report_source: ProtectReportSource,
    /**The type of incident being reported.

`USER_ACCOUNT_TAKEOVER` - Indicates that a legitimate user's account was accessed or controlled by an unauthorized party.

`FALSE_IDENTITY` - Indicates that a user created an account using stolen or fabricated identity information.

`STOLEN_IDENTITY` - Indicates that a user created an account using identity information belonging to a real individual without their consent.

`SYNTHETIC_IDENTITY` - Indicates that a user created an account using a fake or partially fabricated identity (e.g., combining real and fake information to form a new persona).

`MULTIPLE_USER_ACCOUNTS` - Indicates that the same individual is operating multiple accounts in violation of policy.

`SCAM_VICTIM` - Indicates that the user was tricked into authorizing or sending funds as part of a scam.

`BANK_ACCOUNT_TAKEOVER` - Indicates that a user's linked bank account was accessed or misused by an unauthorized party.

`BANK_CONNECTION_REVOKED` - Indicates that a linked bank account connection was revoked by the financial institution, often due to suspected misuse, fraud, or security concerns.

`CARD_TESTING` - Indicates that a card was used in small or repeated transactions to test its validity.

`UNAUTHORIZED_TRANSACTION` - Indicates that a transaction was made without the user's consent or authorization.

`CARD_CHARGEBACK` - Indicates that a card transaction was reversed via a chargeback claim.

`ACH_RETURN` - Indicates that an ACH transaction was returned or reversed by the bank.

`DISPUTE` - Indicates that a user filed a dispute regarding a transaction or account activity.

`FIRST_PARTY_FRAUD` - Indicates that a user intentionally misrepresented themselves or their actions for financial gain.

`MISSED_PAYMENT` - Indicates that a user failed to make a required payment on time.

`LOAN_STACKING` - Indicates that a user applied for or took out multiple loans simultaneously beyond their ability to repay.

`MONEY_LAUNDERING` - Indicates that funds are being moved through accounts to obscure their illicit origin.

`NO_FRAUD` - Indicates that an investigation determined no fraudulent activity occurred on user/event (positive label).

`OTHER` - Indicates that the case involves fraud or financial risk not covered by other report types.*/
    pub report_type: ProtectReportType,
}
impl std::fmt::Display for ProtectReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
