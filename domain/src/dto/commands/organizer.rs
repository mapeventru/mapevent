use crate::{
    dto::requests::organizer::OrganizerCreationRequest,
    entities::{email::Email, organizer::OrganizerName, phone::Phone, tg_account::TgAccount},
    errors::{ApiError, ErrorHandlingUtils},
};

use optional_struct::optional_struct;

#[derive(Clone)]
#[optional_struct]
pub struct OrganizerCreationData {
    pub name: OrganizerName,
    pub email: Option<Email>,
    pub phone: Option<Phone>,
    pub tg_account: Option<TgAccount>,
}

impl OrganizerCreationData {
    pub fn from_request(request: OrganizerCreationRequest) -> Result<Self, ApiError> {
        let name = OrganizerName::new(&request.name).map_err(|e| {
            ErrorHandlingUtils::invalid_request_data_format(&e.to_string(), Some(Box::new(e)))
        })?;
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
        Ok(OrganizerCreationData::new(name, email, phone, tg_account))
    }

    pub fn new(
        name: OrganizerName,
        email: Option<Email>,
        phone: Option<Phone>,
        tg_account: Option<TgAccount>,
    ) -> Self {
        Self {
            name,
            email,
            phone,
            tg_account,
        }
    }
}
