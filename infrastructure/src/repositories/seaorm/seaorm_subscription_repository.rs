use crate::repositories::seaorm::entity::category_subscriptions;
use crate::repositories::seaorm::entity::category_subscriptions::ActiveModel as SubscriptionActiveModel;
use crate::repositories::seaorm::entity::category_subscriptions::Entity as Subscriptions;

use async_trait::async_trait;
use domain::entities::identifiers::SubscriptionID;
use domain::entities::identifiers::UserID;
use domain::entities::pagination::PaginationRequestSanitized;
use domain::entities::subscription::TargetID;
use domain::repositories::subscription_repository::SubscriptionRepository;
use sea_orm::prelude::*;
use sea_orm::ActiveValue::Set;
use sea_orm::QueryFilter;
use sea_orm::QuerySelect;
use sea_orm::{DatabaseConnection, EntityTrait};
use std::error::Error;

mod specification {
    use domain::entities::subscription::Subscription;
    pub type SpecSubscription = Subscription<i32>;
    use domain::dto::commands::subscription::SubscriptionCreationData;
    pub type SpecSubscriptionCreationData = SubscriptionCreationData<i32>;
}

use specification::SpecSubscription as Subscription;
use specification::SpecSubscriptionCreationData as SubscriptionCreationData;

#[derive(Debug, Clone)]
pub struct SeaormSubscriptionRepository {
    db: DatabaseConnection,
}

impl SeaormSubscriptionRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl SubscriptionRepository<i32> for SeaormSubscriptionRepository {
    async fn find_by_id(
        &self,
        id: SubscriptionID<i32>,
    ) -> Result<Option<Subscription>, Box<dyn Error + Send + Sync>> {
        let find_result: Option<category_subscriptions::Model> =
            Subscriptions::find_by_id(*id.inner()).one(&self.db).await?;
        if let Some(db_subscription) = find_result {
            let user_id = db_subscription.user_id.into();
            let target_id = TargetID::EventCategory(db_subscription.category_id.into());
            let subscription = Subscription::new(
                SubscriptionID::<i32>::new(db_subscription.id),
                user_id,
                target_id,
            );
            return Ok(Some(subscription));
        }
        Ok(None)
    }

    async fn find_all(&self) -> Result<Vec<Subscription>, Box<dyn Error + Send + Sync>> {
        let db_subscriptions: Vec<category_subscriptions::Model> =
            Subscriptions::find().all(&self.db).await?;
        let mut subscriptions = Vec::<Subscription>::new();
        for db_subscription in db_subscriptions {
            let user_id = db_subscription.user_id.into();
            let target_id = TargetID::EventCategory(db_subscription.category_id.into());
            let subscription = Subscription::new(
                SubscriptionID::<i32>::new(db_subscription.id),
                user_id,
                target_id,
            );
            subscriptions.push(subscription);
        }
        return Ok(subscriptions);
    }

    async fn create(
        &self,
        subscription_creation_data: SubscriptionCreationData,
    ) -> Result<SubscriptionID<i32>, Box<dyn Error + Send + Sync>> {
        let new_subscription_active_model = SubscriptionActiveModel {
            user_id: Set(*subscription_creation_data.user_id.inner()),
            category_id: Set(subscription_creation_data.target_id.to_int()),
            ..Default::default()
        };
        let created_subscription = new_subscription_active_model.insert(&self.db).await?;
        Ok(created_subscription.id.into())
    }

    async fn update<'a>(
        &self,
        subscription: &'a Subscription,
    ) -> Result<SubscriptionID<i32>, Box<dyn Error + Send + Sync>> {
        let updated_subscription_active_model = SubscriptionActiveModel {
            user_id: Set(*subscription.get_user_id().inner()),
            category_id: Set(subscription.get_target_id().to_int()),
            ..Default::default()
        };
        let updated_subscription = updated_subscription_active_model.update(&self.db).await?;
        Ok(updated_subscription.id.into())
    }

    async fn delete(
        &self,
        subscription_id: SubscriptionID<i32>,
    ) -> Result<SubscriptionID<i32>, Box<dyn Error + Send + Sync>> {
        Subscriptions::delete_by_id(*subscription_id.inner())
            .exec(&self.db)
            .await?;
        Ok(subscription_id)
    }

    async fn find_by_user_id(
        &self,
        user_id: UserID<i32>,
        pagination: PaginationRequestSanitized,
    ) -> Result<Vec<Subscription>, Box<dyn Error + Send + Sync>> {
        let offset = pagination.get_offset();
        let limit = pagination.get_page_size();
        let db_subscriptions = Subscriptions::find()
            .offset(offset)
            .limit(limit)
            .filter(category_subscriptions::Column::UserId.eq(*user_id.inner()))
            .all(&self.db)
            .await?;
        let mut subscriptions = vec![];
        for db_subscription in db_subscriptions {
            let user_id = db_subscription.user_id.into();
            let target_id = TargetID::EventCategory(db_subscription.category_id.into());
            let subscription = Subscription::new(
                SubscriptionID::<i32>::new(db_subscription.id),
                user_id,
                target_id,
            );
            subscriptions.push(subscription);
        }
        Ok(subscriptions)
    }

    async fn find_by_target_id(
        &self,
        target_id: TargetID<i32>,
    ) -> Result<Vec<Subscription>, Box<dyn Error + Send + Sync>> {
        let db_subscriptions = Subscriptions::find()
            .filter(category_subscriptions::Column::CategoryId.eq(target_id.to_int()))
            .all(&self.db)
            .await?;
        let mut subscriptions = vec![];
        for db_subscription in db_subscriptions {
            let user_id = db_subscription.user_id.into();
            let target_id = TargetID::EventCategory(db_subscription.category_id.into());
            let subscription = Subscription::new(
                SubscriptionID::<i32>::new(db_subscription.id),
                user_id,
                target_id,
            );
            subscriptions.push(subscription);
        }
        Ok(subscriptions)
    }

    async fn get_last_page_number(
        &self,
        page_size: u64,
    ) -> Result<u64, Box<dyn Error + Send + Sync>> {
        let count = Subscriptions::find().count(&self.db).await?;
        let max_page = count / page_size;
        Ok(max_page)
    }
}
