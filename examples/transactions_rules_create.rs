#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
use plaid::request::transactions_rules_create::TransactionsRulesCreateRequired;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let client_user_id = "your client user id";
    let pfc_detailed_category = "your pfc detailed category";
    let pfc_primary_category = "your pfc primary category";
    let rule_details = TransactionsRuleDetails {
        field: TransactionsRuleField::TransactionId,
        query: "your query".to_owned(),
        type_: TransactionsRuleType::ExactMatch,
    };
    let response = client
        .transactions_rules_create(TransactionsRulesCreateRequired {
            client_user_id,
            pfc_detailed_category,
            pfc_primary_category,
            rule_details,
        })
        .await
        .unwrap();
    println!("{:#?}", response);
}
