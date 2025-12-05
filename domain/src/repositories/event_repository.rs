use crate::dto::commands::event::EventCreationData;
use crate::entities::event::{Event, EventFilterSanitized};
use crate::entities::identifiers::{EventID, Identifier, LocationID, OrganizerID, UserID};

use async_trait::async_trait;
use mockall::automock;
use mockall::predicate::*;
use std::error::Error;

type SearchEventsResult<ID> = (Vec<Event<ID>>, u64);

#[automock]
#[async_trait]
pub trait EventRepository<ID>: Send + Sync
where
    ID: Identifier,
{
    async fn find_by_id(
        &self,
        id: EventID<ID>,
    ) -> Result<Option<Event<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_all(&self) -> Result<Vec<Event<ID>>, Box<dyn Error + Send + Sync>>;
    async fn create(
        &self,
        entity_creation_data: EventCreationData<ID>,
        user_id: UserID<ID>,
    ) -> Result<EventID<ID>, Box<dyn Error + Send + Sync>>;
    async fn update<'a>(
        &self,
        entity: &'a Event<ID>,
    ) -> Result<EventID<ID>, Box<dyn Error + Send + Sync>>;
    async fn delete(&self, id: EventID<ID>) -> Result<EventID<ID>, Box<dyn Error + Send + Sync>>;
    async fn find_by_location_id(
        &self,
        location_id: LocationID<ID>,
    ) -> Result<Vec<Event<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_by_organizer_id(
        &self,
        organizer_id: OrganizerID<ID>,
    ) -> Result<Vec<Event<ID>>, Box<dyn Error + Send + Sync>>;
    async fn search_events<'a>(
        &self,
        filter: &'a EventFilterSanitized<ID>,
    ) -> Result<SearchEventsResult<ID>, Box<dyn Error + Send + Sync>>;
    async fn withdraw_event(
        &self,
        id: EventID<ID>,
    ) -> Result<EventID<ID>, Box<dyn Error + Send + Sync>>;
    async fn publish_event(
        &self,
        id: EventID<ID>,
    ) -> Result<EventID<ID>, Box<dyn Error + Send + Sync>>;
    async fn get_last_page_number(
        &self,
        page_size: u64,
    ) -> Result<u64, Box<dyn Error + Send + Sync>>;
}
