use crate::{
    dto::requests::user::{UserCreationRequest, UserEditRequest},
    entities::{
        email::Email,
        identifiers::Identifier,
        phone::Phone,
        tg_account::TgAccount,
        user::{FirstName, LastName, UserRole},
    },
    errors::{ApiError, ErrorHandlingUtils},
};
use optional_struct::optional_struct;
use std::marker::PhantomData;

#[derive(Clone)]
#[optional_struct]
pub struct UserCreationData<ID: Identifier> {
    pub role: UserRole,
    pub first_name: Option<FirstName>,
    pub last_name: Option<LastName>,
    pub email: Option<Email>,
    pub phone: Option<Phone>,
    pub tg_account: TgAccount,
    _id: PhantomData<ID>,
}

impl<ID: Identifier> UserCreationData<ID> {
    pub fn from_request(request: UserCreationRequest) -> Result<Self, ApiError> {
        let first_name = request
            .first_name
            .map(|raw_first_name| {
                FirstName::new(&raw_first_name).map_err(|e| {
                    ErrorHandlingUtils::invalid_request_data_format(
                        &e.to_string(),
                        Some(Box::new(e)),
                    )
                })
            })
            .transpose()?;

        let last_name = request
            .last_name
            .map(|raw_last_name| {
                LastName::new(&raw_last_name).map_err(|e| {
                    ErrorHandlingUtils::invalid_request_data_format(
                        &e.to_string(),
                        Some(Box::new(e)),
                    )
                })
            })
            .transpose()?;

        let email = request
            .email
            .map(|e| {
                Email::new(&e).map_err(|e| {
                    ErrorHandlingUtils::invalid_request_data_format(
                        &e.to_string(),
                        Some(Box::new(e)),
                    )
                })
            })
            .transpose()?;
        let phone = request
            .phone
            .map(|e| {
                Phone::new(&e).map_err(|e| {
                    ErrorHandlingUtils::invalid_request_data_format(
                        &e.to_string(),
                        Some(Box::new(e)),
                    )
                })
            })
            .transpose()?;
        let tg_account = TgAccount::new(&request.tg_account).map_err(|e| {
            ErrorHandlingUtils::invalid_request_data_format(&e.to_string(), Some(Box::new(e)))
        })?;
        Ok(UserCreationData::new(
            first_name, last_name, email, phone, tg_account,
        ))
    }

    pub fn new(
        first_name: Option<FirstName>,
        last_name: Option<LastName>,
        email: Option<Email>,
        phone: Option<Phone>,
        tg_account: TgAccount,
    ) -> Self {
        Self {
            role: UserRole::Default,
            first_name,
            last_name,
            email,
            phone,
            tg_account,
            _id: PhantomData,
        }
    }
}

impl<ID: Identifier> OptionalUserCreationData<ID> {
    pub fn from_request(request: UserEditRequest) -> Result<Self, ApiError> {
        // let user_id = UserID::from_str(&request.user_id).map_err(|e| {
        //     let err_msg = format!("'{}'", e.message);
        //     ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
        // })?;

        let role = request
            .role
            .map(|role_name| {
                UserRole::from_str(role_name.as_str()).map_err(|e| {
                    ErrorHandlingUtils::invalid_request_data_format(
                        &e.to_string(),
                        Some(Box::new(e)),
                    )
                })
            })
            .transpose()?;

        let first_name = if let Some(request_first_name) = request.first_name {
            Some(FirstName::new(&request_first_name).map_err(|e| {
                ErrorHandlingUtils::invalid_request_data_format(&e.to_string(), Some(Box::new(e)))
            })?)
        } else {
            None
        };

        let last_name = if let Some(request_last_name) = request.last_name {
            Some(LastName::new(&request_last_name).map_err(|e| {
                ErrorHandlingUtils::invalid_request_data_format(&e.to_string(), Some(Box::new(e)))
            })?)
        } else {
            None
        };

        let email = request
            .email
            .map(|e| {
                Email::new(&e).map_err(|e| {
                    ErrorHandlingUtils::invalid_request_data_format(
                        &e.to_string(),
                        Some(Box::new(e)),
                    )
                })
            })
            .transpose()?;
        let phone = request
            .phone
            .map(|e| {
                Phone::new(&e).map_err(|e| {
                    ErrorHandlingUtils::invalid_request_data_format(
                        &e.to_string(),
                        Some(Box::new(e)),
                    )
                })
            })
            .transpose()?;

        let tg_account = request
            .tg_account
            .map(|e| {
                TgAccount::new(&e).map_err(|e| {
                    ErrorHandlingUtils::invalid_request_data_format(
                        &e.to_string(),
                        Some(Box::new(e)),
                    )
                })
            })
            .transpose()?;

        Ok(Self {
            role,
            first_name,
            last_name,
            email,
            phone,
            tg_account,
            _id: Some(PhantomData),
        })
    }
}
