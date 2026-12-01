#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let webhook = "your webhook";
    let response = client
        .cra_monitoring_insights_subscribe(webhook)
        .income_categories(vec![CreditBankIncomeCategory::Salary])
        .item_id("your item id")
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
