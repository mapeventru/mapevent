use super::identifiers::{Identifier, UserID};
use crate::entities::email::Email;
use crate::entities::phone::Phone;
use crate::entities::tg_account::TgAccount;
use crate::errors::{ApiError, StatusCode};
use crate::validators::user_name_validator::is_valid_name;
use crate::{dto::commands::user::UserCreationData, entities::password_hash::PasswordHash};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize, Serializer};
use std::fmt::{Debug, Display, Error, Formatter};
use std::str::FromStr;

#[derive(Clone, Debug, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
pub enum UserRole {
    Default = 0,
    AdAgent = 1,
    Moderator = 2,
    System = 3,
}

impl UserRole {
    // System role shouldn't be serializable
    #[allow(dead_code)]
    pub fn from_int(role_id: usize) -> Result<Self, UserRoleConversionError> {
        match role_id {
            0 => Ok(Self::Default),
            1 => Ok(Self::AdAgent),
            2 => Ok(Self::Moderator),
            _ => Err(UserRoleConversionError::new(&format!(
                "incorrect role_id: '{:}'",
                role_id
            ))),
        }
    }

    // pub fn from_str(role_name: &str) -> Result<Self, UserRoleConversionError> {
    //     match role_name.to_lowercase().as_str() {
    //         "default" => Ok(Self::Default),
    //         "ad_agent" => Ok(Self::AdAgent),
    //         "moderator" => Ok(Self::Moderator),
    //         _ => Err(UserRoleConversionError::new(&format!(
    //             "incorrect role_name: '{}'",
    //             role_name
    //         ))),
    //     }
    // }

    pub fn to_int(&self) -> usize {
        *self as usize
    }

    pub fn to_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::AdAgent => "ad_agent",
            Self::Moderator => "moderator",
            Self::System => "system",
        }
    }
}

impl FromStr for UserRole {
    type Err = ApiError;

    fn from_str(s: &str) -> Result<Self, ApiError> {
        match s.to_lowercase().as_str() {
            "default" => Ok(Self::Default),
            "ad_agent" => Ok(Self::AdAgent),
            "moderator" => Ok(Self::Moderator),
            _ => Err(ApiError {
                code: StatusCode::InvalidRequestData,
                message: format!("Incorrect role_name: {}", s),
                error: None,
            }),
        }
    }
}

#[derive(Debug)]
pub struct UserRoleConversionError {
    error_message: String,
}

impl UserRoleConversionError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for UserRoleConversionError {}

impl Display for UserRoleConversionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while converting to UserRole instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FirstName(pub String);

impl FirstName {
    pub fn new(name: &str) -> Result<Self, ApiError> {
        if !is_valid_name(name) {
            return Err(ApiError {
                code: StatusCode::InvalidRequestData,
                message: format!("Incorrect first name: {}", name),
                error: None,
            });
        }
        Ok(Self(name.to_owned()))
    }
}

impl PartialEq<str> for FirstName {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

#[derive(Debug)]
pub struct FirstNameCreationError {
    error_message: String,
}

impl FirstNameCreationError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for FirstNameCreationError {}

impl Display for FirstNameCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while creating FirstName instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LastName(pub String);

impl LastName {
    pub fn new(name: &str) -> Result<Self, ApiError> {
        if !is_valid_name(name) {
            return Err(ApiError {
                code: StatusCode::InvalidRequestData,
                message: format!("Incorrect last name: {}", name),
                error: None,
            });
        }
        Ok(Self(name.to_owned()))
    }
}

impl PartialEq<str> for LastName {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

#[derive(Debug)]
pub struct LastNameCreationError {
    error_message: String,
}

impl LastNameCreationError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for LastNameCreationError {}

impl Display for LastNameCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while creating FirstName instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct User<ID: Identifier> {
    id: UserID<ID>,
    #[serde(serialize_with = "serialize_role_as_string")]
    role: UserRole,
    first_name: Option<FirstName>,
    last_name: Option<LastName>,
    email: Option<Email>,
    phone: Option<Phone>,
    tg_account: TgAccount,
    rating: u32,
    password_hash: Option<PasswordHash>,
    password_created: Option<DateTime<Utc>>,
}

impl<ID: Identifier> User<ID> {
    pub const DEFAULT_RATING: u32 = 100;

    // pub fn new(
    //     id: UserID<ID>,
    //     first_name: FirstName,
    //     last_name: LastName,
    //     email: Option<Email>,
    //     phone: Option<Phone>,
    //     tg_account: TgAccount,
    // ) -> Self {
    //     Self {
    //         id,
    //         role: UserRole::Default,
    //         first_name,
    //         last_name,
    //         email,
    //         phone,
    //         tg_account,
    //         rating: User::<ID>::DEFAULT_RATING,
    //     }
    // }
    pub fn new(id: UserID<ID>, data: UserCreationData<ID>) -> Self {
        Self {
            id,
            role: data.role,
            first_name: data.first_name,
            last_name: data.last_name,
            email: data.email,
            phone: data.phone,
            tg_account: data.tg_account,
            rating: User::<ID>::DEFAULT_RATING,
            password_hash: data.password_hash,
            password_created: data.password_created,
        }
    }
    pub fn get_id(&self) -> &UserID<ID> {
        &self.id
    }
    pub fn get_role(&self) -> UserRole {
        self.role
    }
    pub fn get_first_name(&self) -> Option<&FirstName> {
        self.first_name.as_ref()
    }
    pub fn get_last_name(&self) -> Option<&LastName> {
        self.last_name.as_ref()
    }
    pub fn get_email(&self) -> Option<&Email> {
        self.email.as_ref()
    }
    pub fn get_phone(&self) -> Option<&Phone> {
        self.phone.as_ref()
    }
    pub fn get_tg_account(&self) -> &TgAccount {
        &self.tg_account
    }
    pub fn get_rating(&self) -> u32 {
        self.rating
    }
    pub fn is_password_set(&self) -> bool {
        self.password_hash.is_some()
    }
    pub fn get_password_hash(&self) -> Option<PasswordHash> {
        self.password_hash.clone()
    }
    pub fn get_password_created(&self) -> Option<DateTime<Utc>> {
        self.password_created
    }
    pub fn set_role(&mut self, new_role: UserRole) {
        self.role = new_role
    }
    pub fn set_first_name(&mut self, new_first_name: Option<FirstName>) {
        self.first_name = new_first_name
    }
    pub fn set_last_name(&mut self, new_last_name: Option<LastName>) {
        self.last_name = new_last_name
    }
    pub fn set_email(&mut self, new_email: Option<Email>) {
        self.email = new_email
    }
    pub fn set_phone(&mut self, new_phone: Option<Phone>) {
        self.phone = new_phone
    }
    pub fn set_tg_account(&mut self, new_tg_account: TgAccount) {
        self.tg_account = new_tg_account
    }
    pub fn set_rating(&mut self, new_rating: u32) {
        self.rating = new_rating
    }
    pub fn set_password_hash(
        &mut self,
        new_password_hash: Option<PasswordHash>,
        new_password_created: Option<DateTime<Utc>>,
    ) {
        self.password_hash = new_password_hash;
        self.password_created = new_password_created;
    }
}

// impl<ID: Identifier> Display for User<ID> {
//     fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
//         write!(
//             f,
//             "user [{:?}] [{:?}] has tg_account {}",
//             self.id, self.role, self.tg_account.0
//         )
//     }
// }

impl<ID: Identifier> Display for User<ID> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(
            f,
            "user [{:?}] [{:?}] has tg_account {:?}; f_name: {:?}; l_name: {:?}; phone: {:?}; role: {:?}, rating: {:?}; ph: {:?}",
            self.id, self.role, self.tg_account.0, self.first_name, self.last_name, self.phone, self.role, self.rating, self.password_hash
        )
    }
}

fn serialize_role_as_string<S>(role: &UserRole, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_u64(role.to_int() as u64)
}
