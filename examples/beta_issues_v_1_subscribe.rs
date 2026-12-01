#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let issue_id = "your issue id";
    let webhook = "your webhook";
    let response = client.beta_issues_v1_subscribe(issue_id, webhook).await.unwrap();
    println!("{:#?}", response);
}
