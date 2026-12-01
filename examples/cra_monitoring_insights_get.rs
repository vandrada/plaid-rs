#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let consumer_report_permissible_purpose = MonitoringConsumerReportPermissiblePurpose::AccountReviewCredit;
    let response = client
        .cra_monitoring_insights_get(consumer_report_permissible_purpose)
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
