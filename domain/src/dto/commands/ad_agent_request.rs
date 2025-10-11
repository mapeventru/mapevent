use crate::{
    dto::requests::ad_agent_request::AdAgentRequestCreationRequest,
    entities::identifiers::{Identifier, UserID},
    errors::{ApiError, ErrorHandlingUtils},
};

use chrono::{DateTime, Utc};
use optional_struct::optional_struct;
use serde::Deserialize;
use std::str::FromStr;

#[derive(Debug, Clone, Deserialize)]
#[optional_struct]
pub struct AdAgentRequestCreationData<ID: Identifier> {
    pub user_id: UserID<ID>,
    pub created_at: DateTime<Utc>,
}

impl<ID: Identifier> AdAgentRequestCreationData<ID> {
    pub fn from_request(request: AdAgentRequestCreationRequest) -> Result<Self, ApiError> {
        let user_id = UserID::from_str(&request.user_id).map_err(|e| {
            let err_msg = format!(": '{}'", e.message);
            ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
        })?;
        Ok(AdAgentRequestCreationData::new(user_id))
    }

    pub fn new(user_id: UserID<ID>) -> Self {
        let created_at = Utc::now();
        Self {
            user_id,
            created_at,
        }
    }
}
