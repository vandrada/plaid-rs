#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .cra_check_report_cashflow_insights_get()
        .options(CraCheckReportCashflowInsightsGetOptions {
            attributes_version: Some(CashflowAttributesVersion::V10),
        })
        .third_party_user_token("your third party user token")
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
