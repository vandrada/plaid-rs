#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let access_token = "your access token";
    let days_requested = 1;
    let response = client
        .cashflow_report_get(access_token, days_requested)
        .count(1)
        .cursor("your cursor")
        .options(CashflowReportGetRequestOptions {
            account_ids: Some(vec!["your account ids".to_owned()]),
        })
        .await
        .unwrap();
    println!("{:#?}", response);
}
