use serde::Serialize;

use crate::errors::{ApiError, StatusCode};

use super::identifiers::{CategoryID, Identifier, LocationID, OrganizerID, SubscriptionID, UserID};
use std::{
    fmt::{Debug, Display, Error, Formatter},
    str::FromStr,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum TargetID<ID: Identifier> {
    EventCategory(CategoryID<ID>),
    EventLocation(LocationID<ID>),
    EventOrganizer(OrganizerID<ID>),
}

impl<ID: Identifier> TargetID<ID> {
    pub fn to_int(&self) -> ID {
        match &self {
            Self::EventCategory(id) => id.inner().clone(),
            Self::EventLocation(id) => id.inner().clone(),
            Self::EventOrganizer(id) => id.inner().clone(),
        }
    }
    pub fn to_str(&self) -> &str {
        match self {
            TargetID::EventCategory(_) => "EventCategory",
            TargetID::EventLocation(_) => "EventLocation",
            TargetID::EventOrganizer(_) => "EventOrganizer",
        }
    }
    pub fn from_str(category: &str, target_id: &str) -> Result<Self, ApiError> {
        match category {
            "EventCategory" => {
                let category_id = CategoryID::<ID>::from_str(target_id)?;
                Ok(TargetID::EventCategory(category_id))
            }
            "EventLocation" => {
                let location_id = LocationID::<ID>::from_str(target_id)?;
                Ok(TargetID::EventLocation(location_id))
            }
            "EventOrganizer" => {
                let organizer_id = OrganizerID::<ID>::from_str(target_id)?;
                Ok(TargetID::EventOrganizer(organizer_id))
            }
            _ => {
                let err_msg = format!(
                    "Failed to parse TargetID: incorrect category format'{}'",
                    category
                );
                Err(ApiError {
                    code: StatusCode::InvalidRequestData,
                    message: err_msg,
                    error: None,
                })
            }
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Subscription<ID: Identifier> {
    id: SubscriptionID<ID>,
    user_id: UserID<ID>,
    target_id: TargetID<ID>,
}

impl<ID: Identifier> Subscription<ID> {
    pub fn new(id: SubscriptionID<ID>, user_id: UserID<ID>, target_id: TargetID<ID>) -> Self {
        Self {
            id,
            user_id,
            target_id,
        }
    }
    pub fn get_id(&self) -> &SubscriptionID<ID> {
        &self.id
    }
    pub fn get_user_id(&self) -> &UserID<ID> {
        &self.user_id
    }
    pub fn get_target_id(&self) -> &TargetID<ID> {
        &self.target_id
    }
}

impl<ID: Identifier> Display for Subscription<ID> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(
            f,
            "Subscription [{:?}] for user {:?} has target_id {:?} in category {}",
            self.id,
            self.user_id,
            self.target_id,
            self.target_id.to_str()
        )
    }
}
