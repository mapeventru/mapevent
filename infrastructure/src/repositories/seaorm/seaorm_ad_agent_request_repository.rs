use crate::repositories::seaorm::entity::ad_agent_requests;
use crate::repositories::seaorm::entity::ad_agent_requests::ActiveModel as AdAgentActiveModel;
use crate::repositories::seaorm::entity::ad_agent_requests::Entity as AdAgentRequests;
use async_trait::async_trait;
use domain::dto::commands::ad_agent_request::AdAgentRequestCreationData;
use domain::entities::ad_agent_request::AdAgentRequest;
use domain::entities::identifiers::AdAgentRequestID;
use domain::repositories::ad_agent_request_repository::AdAgentRequestRepository;
use sea_orm::prelude::*;
use sea_orm::ActiveValue::Set;
use sea_orm::DatabaseConnection;
use std::error::Error;

#[derive(Debug, Clone)]
pub struct SeaormAdAgentRequestRepository {
    db: DatabaseConnection,
}

impl SeaormAdAgentRequestRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl AdAgentRequestRepository<i32> for SeaormAdAgentRequestRepository {
    async fn create(
        &self,
        ad_agent_request_creation_data: AdAgentRequestCreationData<i32>,
    ) -> Result<AdAgentRequestID<i32>, Box<dyn Error + Send + Sync>> {
        let new_ad_agent_active_model = AdAgentActiveModel {
            user_id: Set(*ad_agent_request_creation_data.user_id.inner()),
            created_at: Set(ad_agent_request_creation_data.created_at.fixed_offset()),
            ..Default::default()
        };
        let created_ad_agent_request = new_ad_agent_active_model.insert(&self.db).await?;
        Ok(created_ad_agent_request.id.into())
    }

    async fn get_all_ad_agent_requests(
        &self,
    ) -> Result<Vec<AdAgentRequest<i32>>, Box<dyn Error + Send + Sync>> {
        let found_requests: Vec<ad_agent_requests::Model> =
            AdAgentRequests::find().all(&self.db).await?;
        let res = found_requests
            .iter()
            .map(|c| AdAgentRequest::new(c.id.into(), c.user_id.into(), c.created_at.into()))
            .collect();
        Ok(res)
    }
}
