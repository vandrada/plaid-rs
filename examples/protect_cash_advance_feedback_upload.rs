#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let feedback_type = CashAdvanceFeedbackType::Decision;
    let file = "your file";
    let response = client
        .protect_cash_advance_feedback_upload(feedback_type, file)
        .await
        .unwrap();
    println!("{:#?}", response);
}
