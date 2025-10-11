use crate::dto::requests::event::EventEditRequest;
use crate::entities::identifiers::EventID;
use crate::errors::{ApiError, ErrorHandlingUtils};
use crate::{
    dto::requests::event::EventCreationRequest,
    entities::{
        coordinates::{Coordinates, Latitude, Longitude},
        event::EventStatus,
        identifiers::{CategoryID, Identifier, LocationID, OrganizerID, UserID},
    },
};

use chrono::{DateTime, Utc};
use optional_struct::optional_struct;
use std::collections::HashSet;
use std::str::FromStr;

#[derive(Clone)]
#[optional_struct]
pub struct EventCreationData<ID: Identifier> {
    pub title: String,
    pub description: String,
    pub status: EventStatus,
    pub user_id: UserID<ID>,
    pub location_id: LocationID<ID>,
    pub organizer_id: OrganizerID<ID>,
    pub category_ids: HashSet<CategoryID<ID>>,
    pub coordinates: Coordinates,
    pub start_datetime: DateTime<Utc>,
    pub end_datetime: DateTime<Utc>,
    pub image_path: String,
}

impl<ID: Identifier> EventCreationData<ID> {
    pub fn from_request(request: EventCreationRequest) -> Result<Self, ApiError> {
        let user_id = UserID::from_str(&request.user_id).map_err(|e| {
            let err_msg = format!("'{}'", e.message);
            ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
        })?;
        let location_id = LocationID::from_str(&request.location_id).map_err(|e| {
            let err_msg = format!("'{}'", e.message);
            ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
        })?;
        let organizer_id = OrganizerID::from_str(&request.organizer_id).map_err(|e| {
            let err_msg = format!("'{}'", e.message);
            ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
        })?;
        let mut category_ids = HashSet::<CategoryID<ID>>::new();
        for category_str in request.category_ids.iter() {
            let category_id = CategoryID::from_str(category_str).map_err(|e| {
                let err_msg = format!("'{}'", e.message);
                ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
            })?;
            category_ids.insert(category_id);
        }
        let raw_latitude = request.latitude.parse::<f64>().map_err(|e| {
            let err_msg = format!(
                "failed to parse coordinates (latitude: '{}', longitude: '{}')",
                request.latitude, request.longitude
            );
            ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
        })?;
        let raw_longitude = request.longitude.parse::<f64>().map_err(|e| {
            let err_msg = format!(
                "failed to parse coordinates (latitude: '{}', longitude: '{}')",
                request.latitude, request.longitude
            );
            ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
        })?;
        let latitude = Latitude::new(raw_latitude).map_err(|e| {
            // let err_msg = format!("'{}'", e);
            ErrorHandlingUtils::invalid_request_data(Some(Box::new(e)))
        })?;
        let longitude = Longitude::new(raw_longitude).map_err(|e| {
            // let err_msg = format!("'{}'", e);
            ErrorHandlingUtils::invalid_request_data(Some(Box::new(e)))
        })?;
        let coordinates = Coordinates::new(latitude, longitude);
        let start_datetime = DateTime::parse_from_rfc3339(&request.start_datetime)
            .map_err(|e| {
                let err_msg = format!(
                    "start_datetime format (should be rfc3339): {}, err: {}",
                    request.start_datetime, e
                );
                ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
            })?
            .to_utc();
        let end_datetime = DateTime::parse_from_rfc3339(&request.end_datetime)
            .map_err(|e| {
                let err_msg = format!(
                    "incorrect end_datetime format (should be rfc3339): {}, err: {}",
                    request.end_datetime, e
                );
                ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
            })?
            .to_utc();
        if start_datetime > end_datetime {
            let err_msg = format!(
                "start_datetime: {} can't be after end_datetime: {}",
                request.start_datetime, request.end_datetime
            );
            return Err(ErrorHandlingUtils::client_error(&err_msg, None));
        }
        Self::new(
            request.title,
            request.description,
            user_id,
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
        user_id: UserID<ID>,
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
            user_id,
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
    ) -> Result<(EventID<ID>, OptionalEventCreationData<ID>), ApiError> {
        let event_id = EventID::from_str(&request.event_id).map_err(|e| {
            let err_msg = format!("'{}'", e.message);
            ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
        })?;

        let status = if let Some(request_status) = &request.status {
            Some(
                EventStatus::from_string(request_status)
                    .map_err(|err_msg| ErrorHandlingUtils::invalid_request_data_format(&err_msg))?,
            )
        } else {
            None
        };

        let user_id = if let Some(request_user_id) = &request.user_id {
            Some(UserID::from_str(request_user_id).map_err(|e| {
                let err_msg = format!("'{}'", e.message);
                ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
            })?)
        } else {
            None
        };

        let location_id = if let Some(request_location_id) = &request.location_id {
            Some(LocationID::from_str(request_location_id).map_err(|e| {
                let err_msg = format!("'{}'", e.message);
                ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
            })?)
        } else {
            None
        };

        let organizer_id = if let Some(request_organizer_id) = &request.organizer_id {
            Some(OrganizerID::from_str(request_organizer_id).map_err(|e| {
                let err_msg = format!("'{}'", e.message);
                ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
            })?)
        } else {
            None
        };

        let category_ids = if let Some(request_category_ids) = &request.category_ids {
            let mut category_ids = HashSet::<CategoryID<ID>>::new();
            for category_str in request_category_ids.iter() {
                let category_id = CategoryID::from_str(category_str).map_err(|e| {
                    let err_msg = format!("'{}'", e.message);
                    ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
                })?;
                category_ids.insert(category_id);
            }
            Some(category_ids)
        } else {
            None
        };

        let latitude = if let Some(request_latitude) = &request.latitude {
            let raw_latitude = request_latitude.parse::<f64>().map_err(|e| {
                let err_msg = format!(
                    "failed to parse coordinates (latitude: '{}')",
                    request_latitude
                );
                ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
            })?;
            Some(Latitude::new(raw_latitude).map_err(|e| {
                // let err_msg = format!("'{}'", e);
                ErrorHandlingUtils::invalid_request_data(Some(Box::new(e)))
            })?)
        } else {
            None
        };

        let longitude = if let Some(request_longitude) = &request.longitude {
            let raw_longitude = request_longitude.parse::<f64>().map_err(|e| {
                let err_msg = format!(
                    "failed to parse coordinates (longitude: '{}')",
                    request_longitude
                );
                ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
            })?;
            Some(Longitude::new(raw_longitude).map_err(|e| {
                // let err_msg = format!("'{}'", e);
                ErrorHandlingUtils::invalid_request_data(Some(Box::new(e)))
            })?)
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
                DateTime::parse_from_rfc3339(request_start_datetime)
                    .map_err(|e| {
                        let err_msg = format!(
                            "start_datetime format (should be rfc3339): {}, err: {}",
                            request_start_datetime, e
                        );
                        ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
                    })?
                    .to_utc(),
            )
        } else {
            None
        };

        let end_datetime = if let Some(request_end_datetime) = &request.end_datetime {
            Some(
                DateTime::parse_from_rfc3339(request_end_datetime)
                    .map_err(|e| {
                        let err_msg = format!(
                            "incorrect end_datetime format (should be rfc3339): {}, err: {}",
                            request_end_datetime, e
                        );
                        ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
                    })?
                    .to_utc(),
            )
        } else {
            None
        };

        if let (Some(start_datetime), Some(end_datetime)) = (start_datetime, end_datetime) {
            if start_datetime > end_datetime {
                let err_msg = format!(
                    "start_datetime: {} can't be after end_datetime: {}",
                    start_datetime, end_datetime
                );
                return Err(ErrorHandlingUtils::client_error(&err_msg, None));
            }
        };

        Ok((
            event_id,
            OptionalEventCreationData {
                title: request.title,
                description: request.description,
                status,
                user_id,
                location_id,
                organizer_id,
                category_ids,
                coordinates,
                start_datetime,
                end_datetime,
                image_path: request.image_path,
            },
        ))
    }

    // #[allow(clippy::too_many_arguments)]
    // pub fn new(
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
    // ) -> Result<OptionalEventCreationData, ApiError> {
    //     if title.is_empty() {
    //         let err_msg = "title must not be empty";
    //         return Err(ErrorHandlingUtils::client_error(err_msg, None));
    //     }
    //     if description.is_empty() {
    //         let err_msg = "description must not be empty";
    //         return Err(ErrorHandlingUtils::client_error(err_msg, None));
    //     }
    //     if image_path.is_empty() {
    //         let err_msg = "path to image must not be empty";
    //         return Err(ErrorHandlingUtils::client_error(err_msg, None));
    //     }
    //     Ok(OptionalEventCreationData {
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
}
