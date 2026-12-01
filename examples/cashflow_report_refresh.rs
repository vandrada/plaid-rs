#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let access_token = "your access token";
    let days_requested = 1;
    let response = client
        .cashflow_report_refresh(access_token, days_requested)
        .await
        .unwrap();
    println!("{:#?}", response);
}
