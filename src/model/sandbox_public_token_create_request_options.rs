use serde::{Serialize, Deserialize};
use super::{
    SandboxPublicTokenCreateRequestOptionsIncomeVerification,
    SandboxPublicTokenCreateRequestOptionsStatements,
    SandboxPublicTokenCreateRequestOptionsTransactions,
};
///An optional set of options to be used when configuring the Item. If specified, must not be `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SandboxPublicTokenCreateRequestOptions {
    ///A set of parameters for income verification options. This field is required if `income_verification` is included in the `initial_products` array.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income_verification: Option<
        SandboxPublicTokenCreateRequestOptionsIncomeVerification,
    >,
    ///Test password to use for the creation of the Sandbox Item. Default value is `pass_good`. You can also use a custom test user — reference one configured in the Dashboard via `override_username`, or set `override_username` to `user_custom` and pass the JSON-stringified custom user configuration object as this field to define one entirely via API. See [Sandbox Custom Users](https://plaid.com/docs/sandbox/user-custom) for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub override_password: Option<String>,
    ///Test username to use for the creation of the Sandbox Item. Default value is `user_good`. You can also use a custom test user — either set this to the username of a custom user configured in the Dashboard, or set it to `user_custom` and pass the JSON-stringified custom user configuration object as `override_password` to define one entirely via API. See [Sandbox Custom Users](https://plaid.com/docs/sandbox/user-custom) for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub override_username: Option<String>,
    ///An optional set of parameters corresponding to statements options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statements: Option<SandboxPublicTokenCreateRequestOptionsStatements>,
    ///An optional set of parameters corresponding to transactions options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transactions: Option<SandboxPublicTokenCreateRequestOptionsTransactions>,
    ///Specify a webhook to associate with the new Item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}
impl std::fmt::Display for SandboxPublicTokenCreateRequestOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
