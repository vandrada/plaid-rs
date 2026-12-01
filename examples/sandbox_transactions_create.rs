#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let access_token = "your access token";
    let transactions = vec![
        CustomSandboxTransaction { account_id : Some("your account id".to_owned()),
        amount : 1.0, date_posted : chrono::Utc::now().date_naive(), date_transacted :
        chrono::Utc::now().date_naive(), description : "your description".to_owned(),
        iso_currency_code : Some("your iso currency code".to_owned()) }
    ];
    let response = client
        .sandbox_transactions_create(access_token, transactions)
        .await
        .unwrap();
    println!("{:#?}", response);
}
