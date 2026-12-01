#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let user_id = "your user id";
    let response = client.cra_servicing_subscription_list(user_id).await.unwrap();
    println!("{:#?}", response);
}
