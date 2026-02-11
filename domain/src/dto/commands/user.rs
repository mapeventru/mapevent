use crate::{
    dto::requests::user::{UserCreationRequest, UserEditRequest},
    entities::{
        email::Email,
        identifiers::Identifier,
        password_hash::PasswordHash,
        phone::Phone,
        tg_account::TgAccount,
        user::{FirstName, LastName, UserRole},
    },
    errors::ApiError,
};
use chrono::{DateTime, Utc};
use optional_struct::optional_struct;
use std::{marker::PhantomData, str::FromStr};

#[derive(Clone)]
#[optional_struct]
pub struct UserCreationData<ID: Identifier> {
    pub role: UserRole,
    pub first_name: Option<FirstName>,
    pub last_name: Option<LastName>,
    pub email: Option<Email>,
    pub phone: Option<Phone>,
    pub tg_account: TgAccount,
    pub password_hash: Option<PasswordHash>,
    pub password_created: Option<DateTime<Utc>>,
    _id: PhantomData<ID>,
}

impl<ID: Identifier> UserCreationData<ID> {
    pub fn from_request(request: UserCreationRequest) -> Result<Self, ApiError> {
        let first_name = request
            .first_name
            .map(|raw_first_name| FirstName::new(&raw_first_name))
            .transpose()?;

        let last_name = request
            .last_name
            .map(|raw_last_name| LastName::new(&raw_last_name))
            .transpose()?;

        let email = request.email.map(|e| Email::new(&e)).transpose()?;
        let phone = request.phone.map(|e| Phone::new(&e)).transpose()?;
        let tg_account = TgAccount::new(&request.tg_account)?;

        let (password_hash, password_created) = match request.password {
            Some(password) => (Some(PasswordHash::new(&password)?), Some(Utc::now())),
            None => (None, None),
        };

        Ok(UserCreationData::new(
            first_name,
            last_name,
            email,
            phone,
            tg_account,
            password_hash,
            password_created,
        ))
    }

    pub fn new(
        first_name: Option<FirstName>,
        last_name: Option<LastName>,
        email: Option<Email>,
        phone: Option<Phone>,
        tg_account: TgAccount,
        password_hash: Option<PasswordHash>,
        password_created: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            role: UserRole::Default,
            first_name,
            last_name,
            email,
            phone,
            tg_account,
            password_hash,
            password_created,
            _id: PhantomData,
        }
    }
}

impl<ID: Identifier> OptionalUserCreationData<ID> {
    pub fn from_request(request: UserEditRequest) -> Result<Self, ApiError> {
        let role = request
            .role
            .map(|role_name| UserRole::from_str(role_name.as_str()))
            .transpose()?;

        let first_name = if let Some(request_first_name) = request.first_name {
            Some(FirstName::new(&request_first_name)?)
        } else {
            None
        };

        let last_name = if let Some(request_last_name) = request.last_name {
            Some(LastName::new(&request_last_name)?)
        } else {
            None
        };

        let email = request.email.map(|e| Email::new(&e)).transpose()?;
        let phone = request.phone.map(|e| Phone::new(&e)).transpose()?;

        let tg_account = request.tg_account.map(|e| TgAccount::new(&e)).transpose()?;

        let (password_hash, password_created) = match request.password {
            Some(password) => (Some(PasswordHash::new(&password)?), Some(Utc::now())),
            None => (None, None),
        };

        Ok(Self {
            role,
            first_name,
            last_name,
            email,
            phone,
            tg_account,
            password_hash,
            password_created,
            _id: Some(PhantomData),
        })
    }
}
