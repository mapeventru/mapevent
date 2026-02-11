use domain::errors::{ApiError, ErrorHandlingUtils};
use std::fmt::{Display, Error, Formatter};
use uuid::Uuid;

pub struct SampleRate(pub u32);

impl SampleRate {
    pub fn new(rate: u32) -> Result<Self, ApiError> {
        if rate > 100 {
            return Err(ErrorHandlingUtils::application_error(
                format!("incorrect log sample rate: {}", rate).as_str(),
                None,
            ));
        }
        Ok(Self(rate))
    }
}

#[derive(Debug)]
pub struct SampleRateCreationError {
    error_message: String,
}

impl SampleRateCreationError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for SampleRateCreationError {}

impl Display for SampleRateCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while creating Email instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}

pub trait Logger: Send + Sync {
    fn trace(&self, id: Uuid, message: &str);
    fn debug(&self, id: Uuid, message: &str);
    fn info(&self, id: Uuid, message: &str);
    fn warn(&self, id: Uuid, message: &str);
    fn error(&self, id: Uuid, message: &str);
    fn critical(&self, id: Uuid, message: &str);
}
