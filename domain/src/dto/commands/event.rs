use crate::dto::requests::event::EventEditRequest;
use crate::errors::{ApiError, ErrorHandlingUtils};
use crate::{
    dto::requests::event::EventCreationRequest,
    entities::{
        coordinates::{Coordinates, Latitude, Longitude},
        event::EventStatus,
        identifiers::{CategoryID, Identifier, LocationID, OrganizerID}, //, UserID
    },
};

use chrono::{DateTime, FixedOffset, Utc};
use optional_struct::optional_struct;
use std::collections::HashSet;
use std::str::FromStr;

#[derive(Clone)]
#[optional_struct]
pub struct EventCreationData<ID: Identifier> {
    pub title: String,
    pub description: String,
    pub status: EventStatus,
    pub location_id: LocationID<ID>,
    pub organizer_id: OrganizerID<ID>,
    pub category_ids: HashSet<CategoryID<ID>>,
    pub coordinates: Coordinates,
    pub start_datetime: DateTime<Utc>,
    pub end_datetime: DateTime<Utc>,
    pub image_path: String,
}

fn parse_datetime(datetime: &str, msg: &str) -> Result<DateTime<FixedOffset>, ApiError> {
    DateTime::parse_from_rfc3339(datetime).map_err(|e| {
        let err_msg = format!("{}: {}, err: {}", msg, datetime, e);
        ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
    })
}

fn check_datetime_asc_ordered(
    start_datetime: DateTime<Utc>,
    end_datetime: DateTime<Utc>,
) -> Result<(), ApiError> {
    if start_datetime >= end_datetime {
        let err_msg = format!(
            "start_datetime: {} can't be after or at the same time as end_datetime: {}",
            start_datetime, end_datetime
        );
        return Err(ErrorHandlingUtils::client_error(&err_msg, None));
    }
    Ok(())
}

impl<ID: Identifier> EventCreationData<ID> {
    pub fn from_request(request: EventCreationRequest) -> Result<Self, ApiError> {
        let location_id = LocationID::from_str(&request.location_id)?;
        let organizer_id = OrganizerID::from_str(&request.organizer_id)?;
        let mut category_ids = HashSet::<CategoryID<ID>>::new();
        for category_str in request.category_ids.iter() {
            let category_id = CategoryID::from_str(category_str)?;
            category_ids.insert(category_id);
        }
        let latitude = Latitude::new(request.latitude)?;
        let longitude = Longitude::new(request.longitude)?;
        let coordinates = Coordinates::new(latitude, longitude);
        let start_datetime = parse_datetime(
            &request.start_datetime,
            "incorrect start_datetime format (should be rfc3339)",
        )?
        .to_utc();
        let end_datetime = parse_datetime(
            &request.end_datetime,
            "incorrect end_datetime format (should be rfc3339)",
        )?
        .to_utc();
        check_datetime_asc_ordered(start_datetime, end_datetime)?;
        Self::new(
            request.title,
            request.description,
            location_id,
            organizer_id,
            category_ids,
            coordinates,
            start_datetime,
            end_datetime,
            request.image_path,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        title: String,
        description: String,
        location_id: LocationID<ID>,
        organizer_id: OrganizerID<ID>,
        category_ids: HashSet<CategoryID<ID>>,
        coordinates: Coordinates,
        start_datetime: DateTime<Utc>,
        end_datetime: DateTime<Utc>,
        image_path: String,
    ) -> Result<Self, ApiError> {
        if title.is_empty() {
            let err_msg = "title must not be empty";
            return Err(ErrorHandlingUtils::client_error(err_msg, None));
        }
        if description.is_empty() {
            let err_msg = "description must not be empty";
            return Err(ErrorHandlingUtils::client_error(err_msg, None));
        }
        if image_path.is_empty() {
            let err_msg = "path to image must not be empty";
            return Err(ErrorHandlingUtils::client_error(err_msg, None));
        }
        Ok(Self {
            title,
            description,
            status: EventStatus::OnModeration,
            location_id,
            organizer_id,
            category_ids,
            coordinates,
            start_datetime,
            end_datetime,
            image_path,
        })
    }
}

impl<ID: Identifier> OptionalEventCreationData<ID> {
    pub fn from_request(
        request: EventEditRequest,
    ) -> Result<OptionalEventCreationData<ID>, ApiError> {
        let status = if let Some(request_status) = &request.status {
            Some(EventStatus::from_str(request_status)?)
        } else {
            None
        };

        let location_id = if let Some(request_location_id) = &request.location_id {
            Some(LocationID::from_str(request_location_id)?)
        } else {
            None
        };

        let organizer_id = if let Some(request_organizer_id) = &request.organizer_id {
            Some(OrganizerID::from_str(request_organizer_id)?)
        } else {
            None
        };

        let category_ids = if let Some(request_category_ids) = &request.category_ids {
            let mut category_ids = HashSet::<CategoryID<ID>>::new();
            for category_str in request_category_ids.iter() {
                let category_id = CategoryID::from_str(category_str)?;
                category_ids.insert(category_id);
            }
            Some(category_ids)
        } else {
            None
        };

        let latitude = if let Some(request_latitude) = request.latitude {
            Some(Latitude::new(request_latitude)?)
        } else {
            None
        };

        let longitude = if let Some(request_longitude) = request.longitude {
            Some(Longitude::new(request_longitude)?)
        } else {
            None
        };

        let coordinates = if let (Some(latitude), Some(longitude)) = (latitude, longitude) {
            Some(Coordinates::new(latitude, longitude))
        } else {
            None
        };

        let start_datetime = if let Some(request_start_datetime) = &request.start_datetime {
            Some(
                parse_datetime(
                    request_start_datetime,
                    "incorrect start_datetime format (should be rfc3339)",
                )?
                .to_utc(),
            )
        } else {
            None
        };

        let end_datetime = if let Some(request_end_datetime) = &request.end_datetime {
            Some(
                parse_datetime(
                    request_end_datetime,
                    "incorrect end_datetime format (should be rfc3339)",
                )?
                .to_utc(),
            )
        } else {
            None
        };

        if let (Some(start_datetime), Some(end_datetime)) = (start_datetime, end_datetime) {
            check_datetime_asc_ordered(start_datetime, end_datetime)?;
        };

        Ok(OptionalEventCreationData {
            title: request.title,
            description: request.description,
            status,
            location_id,
            organizer_id,
            category_ids,
            coordinates,
            start_datetime,
            end_datetime,
            image_path: request.image_path,
        })
    }
}
