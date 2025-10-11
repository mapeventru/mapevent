use std::{error::Error, fmt};

#[derive(Debug)]
pub struct ApiError {
    pub code: u16,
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

    pub fn get_error_code(&self) -> u16 {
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
            code: 400,
            message: String::from(error_message),
            error,
        }
    }
    pub fn invalid_request_data_format(error_message: &str) -> ApiError {
        ApiError {
            code: 400,
            message: String::from(error_message),
            error: None,
        }
    }
    pub fn invalid_request_data(error: Option<Box<dyn Error + Send + Sync>>) -> ApiError {
        let invalid_request_data_message = "Error: invalid request data";
        ApiError {
            code: 400,
            message: String::from(invalid_request_data_message),
            error,
        }
    }
    pub fn unauthorized_error() -> ApiError {
        let unauthorized_message = "Error: not authenticated or token expired";
        ApiError {
            code: 401,
            message: String::from(unauthorized_message),
            error: None,
        }
    }
    pub fn forbidden_error() -> ApiError {
        let forbdden_message = "Error: resource not allowed";
        ApiError {
            code: 403,
            message: String::from(forbdden_message),
            error: None,
        }
    }
    pub fn application_error(
        error_message: &str,
        error: Option<Box<dyn Error + Send + Sync>>,
    ) -> ApiError {
        ApiError {
            code: 500,
            message: String::from(error_message),
            error,
        }
    }
}
