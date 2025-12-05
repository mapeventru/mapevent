use super::coordinates::Coordinates;
use super::identifiers::{CategoryID, EventID, Identifier, LocationID, OrganizerID, UserID};
use crate::dto::commands::event::EventCreationData;
use crate::entities::pagination::{PaginationRequest, PaginationRequestSanitized};
use crate::errors::{ApiError, StatusCode};
use chrono::{DateTime, Utc};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt::{Debug, Display, Error, Formatter};
use std::str::FromStr;

#[derive(Clone, Debug, Deserialize)]
pub struct DateTimeFilter {
    pub start_datetime: DateTime<Utc>,
    pub end_datetime: DateTime<Utc>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CoordinateFilter {
    pub target_coordinates: Coordinates,
    pub distance_km: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CoordinateFilterSanitized {
    pub target_coordinates: Coordinates,
    pub distance_km: f64,
}

impl CoordinateFilterSanitized {
    pub fn new(filter: CoordinateFilter, max_distance_km: f64) -> Self {
        let CoordinateFilter {
            target_coordinates,
            distance_km,
        } = filter;
        let distance_km = if let Some(distance_km) = distance_km {
            f64::min(distance_km, max_distance_km)
        } else {
            max_distance_km
        };
        Self {
            target_coordinates,
            distance_km,
        }
    }

    pub fn get_target_coordinates(&self) -> &Coordinates {
        &self.target_coordinates
    }

    pub fn get_distance_km(&self) -> f64 {
        self.distance_km
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct CategoryFilter<ID: Identifier> {
    pub category_ids: HashSet<CategoryID<ID>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LocationFilter<ID: Identifier> {
    pub target_location_id: LocationID<ID>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EventFilter<ID: Identifier> {
    pub datetime_filter: Option<DateTimeFilter>,
    pub coordinate_filter: CoordinateFilter,
    pub category_filter: Option<CategoryFilter<ID>>,
    pub location_filter: Option<LocationFilter<ID>>,
    pub pagination: PaginationRequest,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EventFilterSanitized<ID: Identifier> {
    pub datetime_filter: Option<DateTimeFilter>,
    pub coordinate_filter: CoordinateFilterSanitized,
    pub category_filter: Option<CategoryFilter<ID>>,
    pub location_filter: Option<LocationFilter<ID>>,
    pub pagination: PaginationRequestSanitized,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EventStatus {
    OnModeration = 0,
    Published = 1,
}

impl EventStatus {
    pub fn from_int(value: i32) -> Result<Self, String> {
        let status = match value {
            0 => EventStatus::OnModeration,
            1 => EventStatus::Published,
            _ => return Err(format!("Can't convert '{}' to EventStatus", value)),
        };
        Ok(status)
    }
    pub fn to_int(&self) -> i32 {
        *self as i32
    }
}

impl FromStr for EventStatus {
    type Err = ApiError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lowercased = s.to_lowercase();
        let status = match lowercased.as_str() {
            "on_moderation" => EventStatus::OnModeration,
            "published" => EventStatus::Published,
            _ => {
                return Err(ApiError {
                    code: StatusCode::InvalidRequestData,
                    message: format!("Can't convert '{}' to EventStatus", s),
                    error: None,
                })
            }
        };
        Ok(status)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event<ID: Identifier> {
    id: EventID<ID>,
    title: String,
    description: String,
    status: EventStatus,
    user_id: UserID<ID>,
    location_id: LocationID<ID>,
    organizer_id: OrganizerID<ID>,
    category_ids: HashSet<CategoryID<ID>>,
    coordinates: Coordinates,
    start_datetime: DateTime<Utc>,
    end_datetime: DateTime<Utc>,
    image_path: String,
}

impl<ID: Identifier> Event<ID> {
    // pub fn new(
    //     id: EventID<ID>,
    //     title: String,
    //     description: String,
    //     user_id: UserID<ID>,
    //     location_id: LocationID<ID>,
    //     organizer_id: OrganizerID<ID>,
    //     category_ids: HashSet<CategoryID<ID>>,
    //     coordinates: Coordinates,
    //     start_datetime: DateTime<Utc>,
    //     end_datetime: DateTime<Utc>,
    //     image_path: String,
    // ) -> Result<Self, EventCreationError> {
    //     if title.is_empty() {
    //         return Err(EventCreationError::new("title must not be empty"));
    //     }
    //     if description.is_empty() {
    //         return Err(EventCreationError::new("description must not be empty"));
    //     }
    //     if start_datetime > end_datetime {
    //         return Err(EventCreationError::new(&format!(
    //             "start_datetime: {} can't be after end_datetime: {}",
    //             start_datetime, end_datetime
    //         )));
    //     }
    //     if image_path.is_empty() {
    //         return Err(EventCreationError::new("image path must not be empty"));
    //     }
    //     Ok(Self {
    //         id,
    //         title,
    //         description,
    //         status: EventStatus::OnModeration,
    //         user_id,
    //         location_id,
    //         organizer_id,
    //         category_ids,
    //         coordinates,
    //         start_datetime,
    //         end_datetime,
    //         image_path,
    //     })
    // }
    pub fn new(id: EventID<ID>, data: EventCreationData<ID>, user_id: UserID<ID>) -> Self {
        Self {
            id,
            title: data.title,
            description: data.description,
            status: EventStatus::OnModeration,
            user_id,
            location_id: data.location_id,
            organizer_id: data.organizer_id,
            category_ids: data.category_ids,
            coordinates: data.coordinates,
            start_datetime: data.start_datetime,
            end_datetime: data.end_datetime,
            image_path: data.image_path,
        }
    }
    pub fn get_id(&self) -> &EventID<ID> {
        &self.id
    }
    pub fn get_title(&self) -> &String {
        &self.title
    }
    pub fn set_title(&mut self, new_title: String) {
        self.title = new_title
    }
    pub fn get_description(&self) -> &String {
        &self.description
    }
    pub fn set_description(&mut self, new_description: String) {
        self.description = new_description
    }
    pub fn get_status(&self) -> EventStatus {
        self.status
    }
    pub fn set_status(&mut self, new_status: EventStatus) {
        self.status = new_status;
    }
    pub fn get_user_id(&self) -> &UserID<ID> {
        &self.user_id
    }
    pub fn set_user_id(&mut self, new_user_id: UserID<ID>) {
        self.user_id = new_user_id
    }
    pub fn get_location_id(&self) -> &LocationID<ID> {
        &self.location_id
    }
    pub fn set_location_id(&mut self, location_id: LocationID<ID>) {
        self.location_id = location_id
    }
    pub fn get_organizer_id(&self) -> &OrganizerID<ID> {
        &self.organizer_id
    }
    pub fn set_organizer_id(&mut self, new_organizer_id: OrganizerID<ID>) {
        self.organizer_id = new_organizer_id
    }
    pub fn get_category_ids(&self) -> &HashSet<CategoryID<ID>> {
        &self.category_ids
    }
    pub fn set_category_ids(&mut self, new_category_ids: HashSet<CategoryID<ID>>) {
        self.category_ids = new_category_ids
    }
    pub fn get_coordinates(&self) -> &Coordinates {
        &self.coordinates
    }
    pub fn set_coordinates(&mut self, new_coordinates: Coordinates) {
        self.coordinates = new_coordinates
    }
    pub fn get_start_datetime(&self) -> &DateTime<Utc> {
        &self.start_datetime
    }
    pub fn set_start_datetime(&mut self, new_start_datetime: DateTime<Utc>) {
        self.start_datetime = new_start_datetime
    }
    pub fn get_end_datetime(&self) -> &DateTime<Utc> {
        &self.end_datetime
    }
    pub fn set_end_datetime(&mut self, new_end_datetime: DateTime<Utc>) {
        self.end_datetime = new_end_datetime
    }
    pub fn get_image_path(&self) -> &String {
        &self.image_path
    }
    pub fn set_image_path(&mut self, new_image_path: String) {
        self.image_path = new_image_path
    }
}

impl<ID: Identifier> Display for Event<ID> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(
            f,
            "event [{:?}] \"{}\" starts at {} and ends at {}",
            self.id, self.title, self.start_datetime, self.end_datetime
        )
    }
}

#[derive(Debug)]
pub struct EventCreationError {
    error_message: String,
}

impl EventCreationError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for EventCreationError {}

impl Display for EventCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while creating Event instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}

impl<ID: Identifier> Serialize for Event<ID> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("Event", 13)?;
        state.serialize_field("id", &self.id)?;
        state.serialize_field("title", &self.title)?;
        state.serialize_field("description", &self.description)?;
        state.serialize_field("status", &self.status.to_int())?;
        state.serialize_field("user_id", &self.user_id)?;
        state.serialize_field("location_id", &self.location_id)?;
        state.serialize_field("organizer_id", &self.organizer_id)?;
        state.serialize_field("category_ids", &self.category_ids)?;
        state.serialize_field("latitude", &self.coordinates.get_latitude())?;
        state.serialize_field("longitude", &self.coordinates.get_longitude())?;
        state.serialize_field("start_datetime", &self.start_datetime)?;
        state.serialize_field("end_datetime", &self.end_datetime)?;
        state.serialize_field("image_path", &self.image_path)?;
        state.end()
    }
}
