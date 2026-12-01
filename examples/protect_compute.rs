#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let model = "your model";
    let user = ProtectUser {
        client_user_id: Some("your client user id".to_owned()),
        user_id: Some("your user id".to_owned()),
    };
    let response = client
        .protect_compute(model, user)
        .model_inputs(ProtectModelInputs {
            device: Some(ProtectDeviceModelInputs {
                device_session_id: "your device session id".to_owned(),
            }),
            link: Some(ProtectLinkModelInputs {
                link_session_id: "your link session id".to_owned(),
                require_extracted_data: Some(true),
            }),
        })
        .await
        .unwrap();
    println!("{:#?}", response);
}
