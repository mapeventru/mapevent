use crate::dto::commands::subscription::SubscriptionCreationData;
use crate::entities::identifiers::Identifier;
use crate::entities::identifiers::SubscriptionID;
use crate::entities::identifiers::UserID;
use crate::entities::pagination::PaginationRequestSanitized;
use crate::entities::subscription::{Subscription, TargetID};

use async_trait::async_trait;
use mockall::automock;
use mockall::predicate::*;
use std::error::Error;

#[automock]
#[async_trait]
pub trait SubscriptionRepository<ID>: Send + Sync
where
    ID: Identifier,
{
    async fn find_by_id(
        &self,
        id: SubscriptionID<ID>,
    ) -> Result<Option<Subscription<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_all(&self) -> Result<Vec<Subscription<ID>>, Box<dyn Error + Send + Sync>>;
    async fn create(
        &self,
        entity_creation_data: SubscriptionCreationData<ID>,
    ) -> Result<SubscriptionID<ID>, Box<dyn Error + Send + Sync>>;
    async fn update<'a>(
        &self,
        entity: &'a Subscription<ID>,
    ) -> Result<SubscriptionID<ID>, Box<dyn Error + Send + Sync>>;
    async fn delete(
        &self,
        id: SubscriptionID<ID>,
    ) -> Result<SubscriptionID<ID>, Box<dyn Error + Send + Sync>>;
    async fn find_by_user_id(
        &self,
        user_id: UserID<ID>,
        pagination: PaginationRequestSanitized,
    ) -> Result<Vec<Subscription<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_by_target_id(
        &self,
        target_id: TargetID<ID>,
    ) -> Result<Vec<Subscription<ID>>, Box<dyn Error + Send + Sync>>;
    async fn get_last_page_number(
        &self,
        page_size: u64,
    ) -> Result<u64, Box<dyn Error + Send + Sync>>;
}
