#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let grant_type = OAuthGrantType::RefreshToken;
    let response = client
        .oauth_token(grant_type)
        .audience("your audience")
        .client_secret("your client secret")
        .refresh_token("your refresh token")
        .resource("your resource")
        .scope("your scope")
        .subject_token("your subject token")
        .subject_token_type(OAuthSubjectTokenType::UrnPlaidParamsTokensUser)
        .await
        .unwrap();
    println!("{:#?}", response);
}
