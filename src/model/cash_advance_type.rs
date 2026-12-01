use serde::{Serialize, Deserialize};
/**Required when `is_taken` is `true`.
Indicates if this would be a user's first or repeat cash-advance.

`FIRST` - A user's first cash-advance.

`REPEAT` - A user has previously taken out a cash-advance.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CashAdvanceType {
    #[serde(rename = "FIRST")]
    First,
    #[serde(rename = "REPEAT")]
    Repeat,
}
