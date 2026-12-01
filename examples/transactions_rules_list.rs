#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let client_user_id = "your client user id";
    let response = client.transactions_rules_list(client_user_id).await.unwrap();
    println!("{:#?}", response);
}
