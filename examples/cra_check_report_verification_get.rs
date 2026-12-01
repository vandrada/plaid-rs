#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let reports_requested = vec![CraCheckReportVerificationGetReportType::Voa];
    let response = client
        .cra_check_report_verification_get(reports_requested)
        .employment_refresh_options(CraCheckReportVerificationGetEmploymentRefreshOptions {
            days_requested: 1,
        })
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
