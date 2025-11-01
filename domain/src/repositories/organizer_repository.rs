use crate::dto::commands::organizer::OrganizerCreationData;
use crate::entities::email::Email;
use crate::entities::identifiers::{Identifier, OrganizerID};
use crate::entities::organizer::{Organizer, OrganizerName};
use crate::entities::pagination::PaginationRequestSanitized;
use crate::entities::phone::Phone;
use crate::entities::tg_account::TgAccount;

use async_trait::async_trait;
use mockall::automock;
use mockall::predicate::*;
use std::error::Error;

#[automock]
#[async_trait]
pub trait OrganizerRepository<ID>: Send + Sync
where
    ID: Identifier,
{
    async fn find_by_id(
        &self,
        id: OrganizerID<ID>,
    ) -> Result<Option<Organizer<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_all(&self) -> Result<Vec<Organizer<ID>>, Box<dyn Error + Send + Sync>>;
    async fn create(
        &self,
        entity_creation_data: OrganizerCreationData,
    ) -> Result<OrganizerID<ID>, Box<dyn Error + Send + Sync>>;
    async fn update<'a>(
        &self,
        entity: &'a Organizer<ID>,
    ) -> Result<OrganizerID<ID>, Box<dyn Error + Send + Sync>>;
    async fn delete(
        &self,
        id: OrganizerID<ID>,
    ) -> Result<OrganizerID<ID>, Box<dyn Error + Send + Sync>>;
    async fn find_by_name(
        &self,
        name: &OrganizerName,
    ) -> Result<Option<Organizer<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_by_email(
        &self,
        email: &Email,
    ) -> Result<Option<Organizer<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_by_phone(
        &self,
        phone: &Phone,
    ) -> Result<Option<Organizer<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_by_tg_account(
        &self,
        tg_account: &TgAccount,
    ) -> Result<Option<Organizer<ID>>, Box<dyn Error + Send + Sync>>;
    async fn search(
        &self,
        name: &str,
        pagination: PaginationRequestSanitized,
    ) -> Result<Vec<Organizer<ID>>, Box<dyn Error + Send + Sync>>;
    async fn get_last_page_number(
        &self,
        page_size: u64,
    ) -> Result<u64, Box<dyn Error + Send + Sync>>;
}
