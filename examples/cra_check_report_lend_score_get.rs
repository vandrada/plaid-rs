#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .cra_check_report_lend_score_get()
        .options(CraCheckReportLendScoreGetOptions {
            lend_score_version: Some(PlaidLendScoreVersion::V20),
        })
        .third_party_user_token("your third party user token")
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
