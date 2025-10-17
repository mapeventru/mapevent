use crate::dto::commands::location::LocationCreationData;
use crate::entities::coordinates::Coordinates;
use crate::entities::identifiers::{Identifier, LocationID};
use crate::entities::location::Location;

use async_trait::async_trait;
use mockall::automock;
use mockall::predicate::*;
use std::error::Error;

#[automock]
#[async_trait]
pub trait LocationRepository<ID>: Send + Sync
where
    ID: Identifier,
{
    async fn find_by_id(
        &self,
        id: LocationID<ID>,
    ) -> Result<Option<Location<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_all(&self) -> Result<Vec<Location<ID>>, Box<dyn Error + Send + Sync>>;
    async fn create(
        &self,
        entity_creation_data: LocationCreationData,
    ) -> Result<LocationID<ID>, Box<dyn Error + Send + Sync>>;
    async fn update<'a>(
        &self,
        entity: &'a Location<ID>,
    ) -> Result<LocationID<ID>, Box<dyn Error + Send + Sync>>;
    async fn delete(
        &self,
        id: LocationID<ID>,
    ) -> Result<LocationID<ID>, Box<dyn Error + Send + Sync>>;
    async fn find_by_address(
        &self,
        address: &str,
    ) -> Result<Option<Location<ID>>, Box<dyn Error + Send + Sync>>;
    async fn find_by_coordinates(
        &self,
        coordinates: Coordinates,
        max_distance: f64,
    ) -> Result<Vec<Location<ID>>, Box<dyn Error + Send + Sync>>;
    async fn search(
        &self,
        address: &str,
        page_number: usize,
        page_size: usize,
    ) -> Result<Vec<Location<ID>>, Box<dyn Error + Send + Sync>>;
}
