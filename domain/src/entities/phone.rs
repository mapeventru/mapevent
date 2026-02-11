use crate::{
    errors::{ApiError, StatusCode},
    validators::phone_validator::is_valid_phone_number,
};
use serde::Serialize;
use std::fmt::{Display, Error, Formatter};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Phone(pub String);

impl Phone {
    pub fn new(phone: &str) -> Result<Self, ApiError> {
        if !is_valid_phone_number(phone) {
            return Err(ApiError {
                code: StatusCode::InvalidRequestData,
                message: format!("Incorrect phone number: {}", phone),
                error: None,
            });
        }
        Ok(Self(phone.to_owned()))
    }
}

impl PartialEq<str> for Phone {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

#[derive(Debug)]
pub struct PhoneCreationError {
    error_message: String,
}

impl PhoneCreationError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for PhoneCreationError {}

impl Display for PhoneCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while creating Phone instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}
