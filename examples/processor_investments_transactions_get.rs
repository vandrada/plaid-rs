#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let end_date = chrono::Utc::now().date_naive();
    let processor_token = "your processor token";
    let start_date = chrono::Utc::now().date_naive();
    let response = client
        .processor_investments_transactions_get(end_date, processor_token, start_date)
        .options(InvestmentsTransactionsGetRequestOptions {
            account_ids: Some(vec!["your account ids".to_owned()]),
            async_update: Some(true),
            count: Some(1),
            offset: Some(1),
        })
        .await
        .unwrap();
    println!("{:#?}", response);
}
