#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
use plaid::request::protect_cash_advance_repayment_create::ProtectCashAdvanceRepaymentCreateRequired;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let client_advance_id = "your client advance id";
    let repayment = CashAdvanceRepayment {
        amount_due: Amount {
            iso_currency_code: Some("your iso currency code".to_owned()),
            value: 1.0,
        },
        amount_paid: Some(Amount {
            iso_currency_code: Some("your iso currency code".to_owned()),
            value: 1.0,
        }),
        due_date: chrono::Utc::now().date_naive(),
    };
    let status = CashAdvanceRepaymentStatus::Repaid;
    let user = ProtectUser {
        client_user_id: Some("your client user id".to_owned()),
        user_id: Some("your user id".to_owned()),
    };
    let response = client
        .protect_cash_advance_repayment_create(ProtectCashAdvanceRepaymentCreateRequired {
            client_advance_id,
            repayment,
            status,
            user,
        })
        .repayment_time(chrono::Utc::now())
        .await
        .unwrap();
    println!("{:#?}", response);
}
