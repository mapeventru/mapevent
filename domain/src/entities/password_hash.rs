use serde::Serialize;

use crate::{
    errors::{ApiError, StatusCode},
    validators::password_validator::is_valid_password,
};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use std::fmt::{Display, Error, Formatter};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PasswordHash(pub String);

impl PasswordHash {
    pub fn new(raw_password: &str) -> Result<Self, ApiError> {
        if !is_valid_password(raw_password) {
            return Err(ApiError {
                code: StatusCode::InvalidRequestData,
                message: format!("Incorrect password: {}", raw_password),
                error: None,
            });
        }

        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();

        let password_hash = match argon2.hash_password(raw_password.as_bytes(), &salt) {
            Ok(hash) => hash.to_string(),
            Err(_) => {
                return Err(ApiError {
                    code: StatusCode::ServerError,
                    message: "Password hashing error".to_owned(),
                    error: None,
                });
            }
        };

        Ok(Self(password_hash))
    }

    pub fn from_hash(raw_hash: &str) -> Self {
        Self(raw_hash.to_string())
    }
}

impl PartialEq<str> for PasswordHash {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

#[derive(Debug)]
pub struct PasswordHashCreationError {
    error_message: String,
}

impl PasswordHashCreationError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for PasswordHashCreationError {}

impl Display for PasswordHashCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while creating PasswordHash instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}
