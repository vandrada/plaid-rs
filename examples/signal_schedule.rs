#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
use plaid::request::signal_schedule::SignalScheduleRequired;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let access_token = "your access token";
    let account_id = "your account id";
    let amount = 1.0;
    let client_transaction_id = "your client transaction id";
    let response = client
        .signal_schedule(SignalScheduleRequired {
            access_token,
            account_id,
            amount,
            client_transaction_id,
        })
        .default_payment_method(SignalScheduleDefaultPaymentMethod::SameDayAch)
        .await
        .unwrap();
    println!("{:#?}", response);
}
