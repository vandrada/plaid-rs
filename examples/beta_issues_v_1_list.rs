#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let institution_id = "your institution id";
    let response = client.beta_issues_v1_list(institution_id).await.unwrap();
    println!("{:#?}", response);
}
