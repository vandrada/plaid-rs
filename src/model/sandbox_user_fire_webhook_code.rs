use serde::{Serialize, Deserialize};
///The webhook codes that can be fired by this test endpoint.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum SandboxUserFireWebhookCode {
    #[serde(rename = "USER_CHECK_REPORT_READY")]
    UserCheckReportReady,
    #[serde(rename = "USER_CHECK_REPORT_FAILED")]
    UserCheckReportFailed,
    #[serde(rename = "CHECK_REPORT_READY")]
    CheckReportReady,
    #[serde(rename = "CHECK_REPORT_FAILED")]
    CheckReportFailed,
}
