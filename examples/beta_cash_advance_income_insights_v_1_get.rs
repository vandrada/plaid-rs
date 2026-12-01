#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let user_id = "your user id";
    let response = client
        .beta_cash_advance_income_insights_v1_get(user_id)
        .await
        .unwrap();
    println!("{:#?}", response);
}
