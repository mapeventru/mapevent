use std::{error::Error, fmt};

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u16)]
pub enum StatusCode {
    ClientError = 400,
    Unauthorized = 401,
    Forbidden = 403,
    NotFound = 404,
    InvalidRequestData = 422,
    TooManyRequests = 429,
    ServerError = 500,
}

#[derive(Debug)]
pub struct ApiError {
    pub code: StatusCode,
    pub message: String,
    pub error: Option<Box<dyn Error + Send + Sync>>,
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(error) = &self.error {
            write!(f, "An Error Occurred: {}", error)
        } else {
            write!(
                f,
                "An Error Occurred, Please Try Again! (no additional info)"
            )
        }
    }
}

impl ApiError {
    pub fn get_error_message(&self) -> String {
        String::from(&self.message)
    }

    pub fn get_error_code(&self) -> StatusCode {
        self.code
    }
    pub fn add_message_prefix(&mut self, prefix: &str) {
        self.message = format!("{}: {}", prefix, self.message);
    }
}

impl std::error::Error for ApiError {}

pub struct ErrorHandlingUtils {}

impl ErrorHandlingUtils {
    pub fn client_error(
        error_message: &str,
        error: Option<Box<dyn Error + Send + Sync>>,
    ) -> ApiError {
        ApiError {
            code: StatusCode::ClientError,
            message: String::from(error_message),
            error,
        }
    }
    pub fn not_found_error(
        error_message: &str,
        error: Option<Box<dyn Error + Send + Sync>>,
    ) -> ApiError {
        ApiError {
            code: StatusCode::NotFound,
            message: String::from(error_message),
            error,
        }
    }
    pub fn invalid_request_data_format(
        error_message: &str,
        error: Option<Box<dyn Error + Send + Sync>>,
    ) -> ApiError {
        let invalid_request_data_message =
            format!("Error: invalid request data: ({})", error_message);
        ApiError {
            code: StatusCode::InvalidRequestData,
            message: invalid_request_data_message,
            error: error,
        }
    }
    pub fn unauthorized_error(error_message: &str) -> ApiError {
        let unauthorized_message = format!("Error: not authenticated: ({})", error_message);
        ApiError {
            code: StatusCode::Unauthorized,
            message: String::from(unauthorized_message),
            error: None,
        }
    }
    pub fn forbidden_error(error_message: &str) -> ApiError {
        let forbidden_message = format!("Error: resource not allowed ({})", error_message);
        ApiError {
            code: StatusCode::Forbidden,
            message: String::from(forbidden_message),
            error: None,
        }
    }
    pub fn too_many_requests(error_message: &str) -> ApiError {
        let forbidden_message = format!("Error: too many requests ({})", error_message);
        ApiError {
            code: StatusCode::TooManyRequests,
            message: String::from(forbidden_message),
            error: None,
        }
    }
    pub fn application_error(
        error_message: &str,
        error: Option<Box<dyn Error + Send + Sync>>,
    ) -> ApiError {
        ApiError {
            code: StatusCode::ServerError,
            message: String::from(error_message),
            error,
        }
    }
}
