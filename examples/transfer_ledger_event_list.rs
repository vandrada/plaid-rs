#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .transfer_ledger_event_list()
        .count(1)
        .end_date(chrono::Utc::now())
        .ledger_event_id("your ledger event id")
        .ledger_id("your ledger id")
        .offset(1)
        .originator_client_id("your originator client id")
        .source_id("your source id")
        .source_type(LedgerEventSourceType::Transfer)
        .start_date(chrono::Utc::now())
        .await
        .unwrap();
    println!("{:#?}", response);
}
