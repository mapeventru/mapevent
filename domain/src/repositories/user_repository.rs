use crate::dto::commands::user::UserCreationData;
use crate::entities::email::Email;
use crate::entities::identifiers::{Identifier, UserID};
use crate::entities::phone::Phone;
use crate::entities::tg_account::TgAccount;
use crate::entities::user::User;

use async_trait::async_trait;
use mockall::automock;
use mockall::predicate::*;
use std::error::Error;

#[automock]
#[async_trait]
pub trait UserRepository<ID>: Send + Sync
where
    ID: Identifier,
{
    async fn find_by_id(
        &self,
        id: UserID<ID>,
    ) -> Result<Option<User<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_all(&self) -> Result<Vec<User<ID>>, Box<dyn Error + Send + Sync>>;
    async fn create(
        &self,
        entity_creation_data: UserCreationData<ID>,
    ) -> Result<UserID<ID>, Box<dyn Error + Send + Sync>>;
    async fn update<'a>(
        &self,
        entity: &'a User<ID>,
    ) -> Result<UserID<ID>, Box<dyn Error + Send + Sync>>;
    async fn delete(&self, id: UserID<ID>) -> Result<UserID<ID>, Box<dyn Error + Send + Sync>>;
    async fn find_by_email(
        &self,
        email: &Email,
    ) -> Result<Option<User<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_by_phone(
        &self,
        phone: &Phone,
    ) -> Result<Option<User<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_by_tg_account(
        &self,
        tg_account: &TgAccount,
    ) -> Result<Option<User<ID>>, Box<dyn Error + Send + Sync>>;
}
