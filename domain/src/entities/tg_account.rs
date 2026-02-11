use crate::{
    errors::{ApiError, StatusCode},
    validators::tg_validator::is_valid_tg_account,
};
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Error, Formatter};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub struct TgAccount(pub String);

impl TgAccount {
    pub fn new(tg_account: &str) -> Result<Self, ApiError> {
        if !is_valid_tg_account(tg_account) {
            return Err(ApiError {
                code: StatusCode::InvalidRequestData,
                message: format!("Incorrect tg account: {}", tg_account),
                error: None,
            });
        }
        Ok(Self(tg_account.to_owned()))
    }
}

impl PartialEq<str> for TgAccount {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

#[derive(Debug)]
pub struct TgAccountCreationError {
    error_message: String,
}

impl TgAccountCreationError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for TgAccountCreationError {}

impl Display for TgAccountCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while creating TgAccount instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}
