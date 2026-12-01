#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let decision = CashAdvanceDecisionOutcome::Approved;
    let decision_time = chrono::Utc::now();
    let user = ProtectUser {
        client_user_id: Some("your client user id".to_owned()),
        user_id: Some("your user id".to_owned()),
    };
    let response = client
        .protect_cash_advance_decision_create(decision, decision_time, user)
        .advance_type(CashAdvanceType::First)
        .cash_advance(CashAdvanceInfo {
            amount_approved: Amount {
                iso_currency_code: Some("your iso currency code".to_owned()),
                value: 1.0,
            },
            amount_due: Some(Amount {
                iso_currency_code: Some("your iso currency code".to_owned()),
                value: 1.0,
            }),
            due_date: Some(chrono::Utc::now().date_naive()),
        })
        .client_advance_id("your client advance id")
        .is_taken(true)
        .previous_advance_count(1)
        .await
        .unwrap();
    println!("{:#?}", response);
}
