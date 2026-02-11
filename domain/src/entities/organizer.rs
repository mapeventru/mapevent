use super::identifiers::{Identifier, OrganizerID};
use crate::entities::email::Email;
use crate::entities::phone::Phone;
use crate::entities::tg_account::TgAccount;
use crate::validators::organizer_name_validator::is_valid_name;
use serde::Serialize;
use std::fmt::{Debug, Display, Error, Formatter};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OrganizerName(pub String);

impl OrganizerName {
    pub fn new(name: &str) -> Result<Self, OrganizerNameCreationError> {
        if !is_valid_name(name) {
            return Err(OrganizerNameCreationError::new(&format!(
                "Incorrect name: '{}'",
                name
            )));
        }
        Ok(Self(name.to_owned()))
    }
}

impl PartialEq<str> for OrganizerName {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

#[derive(Debug)]
pub struct OrganizerNameCreationError {
    error_message: String,
}

impl OrganizerNameCreationError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for OrganizerNameCreationError {}

impl Display for OrganizerNameCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while creating OrganizerName instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}

#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Organizer<ID: Identifier> {
    id: OrganizerID<ID>,
    name: OrganizerName,
    email: Option<Email>,
    phone: Option<Phone>,
    tg_account: Option<TgAccount>,
}

impl<ID: Identifier> Organizer<ID> {
    pub fn new(
        id: OrganizerID<ID>,
        name: OrganizerName,
        email: Option<Email>,
        phone: Option<Phone>,
        tg_account: Option<TgAccount>,
    ) -> Self {
        Self {
            id,
            name,
            email,
            phone,
            tg_account,
        }
    }
    pub fn get_id(&self) -> &OrganizerID<ID> {
        &self.id
    }
    pub fn get_name(&self) -> &OrganizerName {
        &self.name
    }
    pub fn get_email(&self) -> Option<&Email> {
        self.email.as_ref()
    }
    pub fn get_phone(&self) -> Option<&Phone> {
        self.phone.as_ref()
    }
    pub fn get_tg_account(&self) -> Option<&TgAccount> {
        self.tg_account.as_ref()
    }
}

impl<ID: Identifier> Display for Organizer<ID> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(f, "organizer [{:?}] {}", self.id, self.name.0)
    }
}
