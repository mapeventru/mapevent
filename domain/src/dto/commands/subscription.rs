use crate::dto::requests::subscription::SubscriptionCreationRequest;
use crate::entities::identifiers::{Identifier, UserID};
use crate::entities::subscription::TargetID;
use crate::errors::ApiError;

use optional_struct::optional_struct;
use std::str::FromStr;

#[derive(Clone)]
#[optional_struct]
pub struct SubscriptionCreationData<ID: Identifier> {
    pub user_id: UserID<ID>,
    pub target_id: TargetID<ID>,
}

impl<ID: Identifier> SubscriptionCreationData<ID> {
    pub fn from_request(request: SubscriptionCreationRequest) -> Result<Self, ApiError> {
        let user_id = UserID::from_str(&request.user_id)?;
        let target_id = TargetID::from_str(&request.category, &request.target_id)?;
        Ok(SubscriptionCreationData::new(user_id, target_id))
    }

    pub fn new(user_id: UserID<ID>, target_id: TargetID<ID>) -> Self {
        Self { user_id, target_id }
    }
}
