#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let client_user_id = "your client user id";
    let rule_id = "your rule id";
    let response = client
        .transactions_rules_remove(client_user_id, rule_id)
        .await
        .unwrap();
    println!("{:#?}", response);
}
