#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let client_user_id = "your client user id";
    let response = client
        .user_create(client_user_id)
        .plaid_new_user_api_enabled(true)
        .consumer_report_user_identity(ConsumerReportUserIdentity {
            date_of_birth: Some(chrono::Utc::now().date_naive()),
            emails: vec!["your emails".to_owned()],
            first_name: "your first name".to_owned(),
            last_name: "your last name".to_owned(),
            phone_numbers: vec!["your phone numbers".to_owned()],
            primary_address: AddressData {
                city: Some("your city".to_owned()),
                country: Some("your country".to_owned()),
                postal_code: Some("your postal code".to_owned()),
                region: Some("your region".to_owned()),
                street: Some("your street".to_owned()),
            },
            ssn_full: Some("your ssn full".to_owned()),
            ssn_last4: Some("your ssn last 4".to_owned()),
        })
        .end_customer("your end customer")
        .identity(ClientUserIdentity {
            addresses: Some(
                vec![
                    ClientUserIdentityAddress { city : Some("your city".to_owned()),
                    country : "your country".to_owned(), postal_code :
                    Some("your postal code".to_owned()), primary : true, region :
                    Some("your region".to_owned()), street1 : Some("your street 1"
                    .to_owned()), street2 : Some("your street 2".to_owned()) }
                ],
            ),
            date_of_birth: Some(chrono::Utc::now().date_naive()),
            emails: Some(
                vec![
                    ClientUserIdentityEmail { data : "your data".to_owned(), primary :
                    true }
                ],
            ),
            id_numbers: Some(
                vec![
                    UserIdNumber { type_ : IdNumberType::ArDni, value : "your value"
                    .to_owned() }
                ],
            ),
            name: Some(ClientUserIdentityName {
                family_name: "your family name".to_owned(),
                given_name: "your given name".to_owned(),
            }),
            phone_numbers: Some(
                vec![
                    ClientUserIdentityPhoneNumber { data : "your data".to_owned(),
                    primary : true }
                ],
            ),
        })
        .with_upgraded_user(true)
        .await
        .unwrap();
    println!("{:#?}", response);
}
