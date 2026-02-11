use crate::dto::commands::ad_agent_request::AdAgentRequestCreationData;
use crate::entities::ad_agent_request::AdAgentRequest;
use crate::entities::identifiers::{AdAgentRequestID, Identifier};

use async_trait::async_trait;
use mockall::automock;
use mockall::predicate::*;
use std::error::Error;

#[automock]
#[async_trait]
pub trait AdAgentRequestRepository<ID>: Send + Sync
where
    ID: Identifier,
{
    async fn create(
        &self,
        ad_agent_request_creation_data: AdAgentRequestCreationData<ID>,
    ) -> Result<AdAgentRequestID<ID>, Box<dyn Error + Send + Sync>>;
    async fn get_all_ad_agent_requests(
        &self,
    ) -> Result<Vec<AdAgentRequest<ID>>, Box<dyn Error + Send + Sync>>;
}
