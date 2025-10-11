use crate::{
    dto::requests::user::UserCreationRequest,
    entities::{
        email::Email,
        phone::Phone,
        tg_account::TgAccount,
        user::{FirstName, LastName, UserRole},
    },
    errors::{ApiError, ErrorHandlingUtils},
};

use optional_struct::optional_struct;

#[derive(Clone)]
#[optional_struct]
pub struct UserCreationData {
    pub role: UserRole,
    pub first_name: FirstName,
    pub last_name: LastName,
    pub email: Option<Email>,
    pub phone: Option<Phone>,
    pub tg_account: TgAccount,
}

impl UserCreationData {
    pub fn from_request(request: UserCreationRequest) -> Result<Self, ApiError> {
        let first_name = FirstName::new(&request.first_name)
            .map_err(|e| ErrorHandlingUtils::invalid_request_data(Some(Box::new(e))))?;
        let last_name = LastName::new(&request.last_name)
            .map_err(|e| ErrorHandlingUtils::invalid_request_data(Some(Box::new(e))))?;
        let email = request
            .email
            .map(|e| {
                Email::new(&e)
                    .map_err(|e| ErrorHandlingUtils::invalid_request_data(Some(Box::new(e))))
            })
            .transpose()?;
        let phone = request
            .phone
            .map(|e| {
                Phone::new(&e)
                    .map_err(|e| ErrorHandlingUtils::invalid_request_data(Some(Box::new(e))))
            })
            .transpose()?;
        let tg_account = TgAccount::new(&request.tg_account)
            .map_err(|e| ErrorHandlingUtils::invalid_request_data(Some(Box::new(e))))?;
        Ok(UserCreationData::new(
            first_name, last_name, email, phone, tg_account,
        ))
    }

    pub fn new(
        first_name: FirstName,
        last_name: LastName,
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
        }
    }
}
