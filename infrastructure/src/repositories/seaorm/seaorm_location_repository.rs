use crate::repositories::seaorm::entity::locations;
use crate::repositories::seaorm::entity::locations::ActiveModel as LocationActiveModel;
use crate::repositories::seaorm::entity::locations::Entity as Locations;
use async_trait::async_trait;
use domain::dto::commands::location::LocationCreationData;
use domain::entities::coordinates::Coordinates;
use domain::entities::coordinates::Latitude;
use domain::entities::coordinates::Longitude;
use domain::entities::identifiers::LocationID;
use domain::entities::pagination::PaginationRequestSanitized;
use domain::repositories::location_repository::LocationRepository;
use sea_orm::prelude::*;
use sea_orm::sea_query::Func;
use sea_orm::ActiveValue::Set;
use sea_orm::QueryFilter;
use sea_orm::QuerySelect;
use sea_orm::{DatabaseConnection, EntityTrait};
use std::error::Error;

mod specification {
    use domain::entities::location::Location;
    pub type SpecLocation = Location<i32>;
}

use specification::SpecLocation as Location;

#[derive(Debug, Clone)]
pub struct SeaormLocationRepository {
    db: DatabaseConnection,
}

impl SeaormLocationRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl LocationRepository<i32> for SeaormLocationRepository {
    async fn find_by_id(
        &self,
        id: LocationID<i32>,
    ) -> Result<Option<Location>, Box<dyn Error + Send + Sync>> {
        let find_result: Option<locations::Model> =
            Locations::find_by_id(*id.inner()).one(&self.db).await?;
        if let Some(db_location) = find_result {
            let latitude = Latitude::new(db_location.latitude)?;
            let longitude = Longitude::new(db_location.longitude)?;
            let coordinates = Coordinates::new(latitude, longitude);
            let location = Location::new(
                LocationID::new(db_location.id),
                db_location.address,
                coordinates,
            );
            return Ok(Some(location));
        }
        Ok(None)
    }

    async fn find_all(&self) -> Result<Vec<Location>, Box<dyn Error + Send + Sync>> {
        let db_locations: Vec<locations::Model> = Locations::find().all(&self.db).await?;
        let mut locations = Vec::<Location>::new();
        for db_location in db_locations {
            let latitude = Latitude::new(db_location.latitude)?;
            let longitude = Longitude::new(db_location.longitude)?;
            let coordinates = Coordinates::new(latitude, longitude);
            let location = Location::new(
                LocationID::<i32>::new(db_location.id),
                db_location.address,
                coordinates,
            );
            locations.push(location);
        }
        return Ok(locations);
    }

    async fn create(
        &self,
        location_creation_data: LocationCreationData,
    ) -> Result<LocationID<i32>, Box<dyn Error + Send + Sync>> {
        let new_location_active_model = LocationActiveModel {
            address: Set(location_creation_data.address),
            latitude: Set(location_creation_data.coordinates.get_latitude().0),
            longitude: Set(location_creation_data.coordinates.get_longitude().0),
            ..Default::default()
        };
        let created_location = new_location_active_model.insert(&self.db).await?;
        Ok(created_location.id.into())
    }

    async fn update<'a>(
        &self,
        location: &'a Location,
    ) -> Result<LocationID<i32>, Box<dyn Error + Send + Sync>> {
        let new_location_active_model = LocationActiveModel {
            id: Set(*location.get_id().inner()),
            address: Set(location.get_address().to_owned()),
            latitude: Set(location.get_coordinates().get_latitude().0),
            longitude: Set(location.get_coordinates().get_longitude().0),
        };
        let updated_location = new_location_active_model.update(&self.db).await?;
        Ok(updated_location.id.into())
    }

    async fn delete(
        &self,
        location_id: LocationID<i32>,
    ) -> Result<LocationID<i32>, Box<dyn Error + Send + Sync>> {
        Locations::delete_by_id(*location_id.inner())
            .exec(&self.db)
            .await?;
        Ok(location_id)
    }

    async fn find_by_address(
        &self,
        address: &str,
    ) -> Result<Option<Location>, Box<dyn Error + Send + Sync>> {
        let find_result = Locations::find()
            .filter(locations::Column::Address.eq(address))
            .one(&self.db)
            .await?;
        if let Some(db_location) = find_result {
            let latitude = Latitude::new(db_location.latitude)?;
            let longitude = Longitude::new(db_location.longitude)?;
            let coordinates = Coordinates::new(latitude, longitude);
            let location = Location::new(
                LocationID::<i32>::new(db_location.id),
                db_location.address,
                coordinates,
            );
            return Ok(Some(location));
        }
        Ok(None)
    }

    async fn find_by_coordinates(
        &self,
        user_coordinates: Coordinates,
        max_distance: f64,
    ) -> Result<Vec<Location>, Box<dyn Error + Send + Sync>> {
        let db_locations: Vec<locations::Model> = Locations::find().all(&self.db).await?;
        let mut locations = Vec::<Location>::new();
        for db_location in db_locations {
            let latitude = Latitude::new(db_location.latitude)?;
            let longitude = Longitude::new(db_location.longitude)?;
            let location_coordinates = Coordinates::new(latitude, longitude);
            if !location_coordinates.in_distance(&user_coordinates, max_distance) {
                continue;
            }
            let location = Location::new(
                LocationID::<i32>::new(db_location.id),
                db_location.address,
                location_coordinates,
            );
            locations.push(location);
        }
        Ok(locations)
    }

    async fn search(
        &self,
        address: &str,
        pagination: PaginationRequestSanitized,
    ) -> Result<Vec<Location>, Box<dyn Error + Send + Sync>> {
        let offset = pagination.get_offset();
        let limit = pagination.get_page_size();
        let search_result = Locations::find()
            .offset(offset)
            .limit(limit)
            .filter(
                Expr::expr(Func::lower(Expr::col(locations::Column::Address)))
                    .like(format!("%{}%", address)),
            )
            .all(&self.db)
            .await?;
        let mut result: Vec<domain::entities::location::Location<i32>> = vec![];
        for db_location in search_result {
            let latitude = Latitude::new(db_location.latitude)?;
            let longitude = Longitude::new(db_location.longitude)?;
            let coordinates = Coordinates::new(latitude, longitude);
            let location = Location::new(
                LocationID::<i32>::new(db_location.id),
                db_location.address,
                coordinates,
            );
            result.push(location);
        }
        Ok(result)
    }

    async fn get_last_page_number(
        &self,
        page_size: u64,
    ) -> Result<u64, Box<dyn Error + Send + Sync>> {
        let count = Locations::find().count(&self.db).await?;
        let max_page = count / page_size;
        Ok(max_page)
    }
}
