use serde::Serialize;

use crate::{
    errors::{ApiError, StatusCode},
    validators::email_validator::is_valid_email,
};
use std::fmt::{Display, Error, Formatter};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Email(pub String);

impl Email {
    pub fn new(raw_email: &str) -> Result<Self, ApiError> {
        if !is_valid_email(raw_email) {
            return Err(ApiError {
                code: StatusCode::InvalidRequestData,
                message: format!("Incorrect email: {}", raw_email),
                error: None,
            });
        }
        Ok(Self(raw_email.to_owned()))
    }
}

impl PartialEq<str> for Email {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

#[derive(Debug)]
pub struct EmailCreationError {
    error_message: String,
}

impl EmailCreationError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for EmailCreationError {}

impl Display for EmailCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while creating Email instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}
