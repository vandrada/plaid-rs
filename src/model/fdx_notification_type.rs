use serde::{Serialize, Deserialize};
///Type of Notification
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FdxNotificationType {
    #[serde(rename = "ACCOUNT_TAKEOVER")]
    AccountTakeover,
    #[serde(rename = "ADDRESS_CHANGED")]
    AddressChanged,
    #[serde(rename = "BALANCE")]
    Balance,
    #[serde(rename = "CONSENT_EXPIRED")]
    ConsentExpired,
    #[serde(rename = "CONSENT_GRANTED")]
    ConsentGranted,
    #[serde(rename = "CONSENT_REVOKED")]
    ConsentRevoked,
    #[serde(rename = "CONSENT_UPDATED")]
    ConsentUpdated,
    #[serde(rename = "CUSTOM")]
    Custom,
    #[serde(rename = "MFA_TARGET_CHANGED")]
    MfaTargetChanged,
    #[serde(rename = "PHONE_CHANGED")]
    PhoneChanged,
    #[serde(rename = "PLANNED_OUTAGE")]
    PlannedOutage,
    #[serde(rename = "RISK")]
    Risk,
    #[serde(rename = "SERVICE")]
    Service,
    #[serde(rename = "SUSPECTED_INCIDENT")]
    SuspectedIncident,
    #[serde(rename = "TAN_ACTIVATED")]
    TanActivated,
    #[serde(rename = "TAN_CREATED")]
    TanCreated,
    #[serde(rename = "TAN_REVOKED")]
    TanRevoked,
    #[serde(rename = "TAN_SUSPENDED")]
    TanSuspended,
}
