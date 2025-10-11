use crate::{
    dto::requests::location::LocationCreationRequest,
    entities::coordinates::{Coordinates, Latitude, Longitude},
    errors::{ApiError, ErrorHandlingUtils},
};

use optional_struct::optional_struct;

#[derive(Clone)]
#[optional_struct]
pub struct LocationCreationData {
    pub address: String,
    pub coordinates: Coordinates,
}

impl LocationCreationData {
    pub fn from_request(request: LocationCreationRequest) -> Result<Self, ApiError> {
        if request.address.trim().is_empty() {
            let err_msg = "address string shouldn't be empty";
            return Err(ErrorHandlingUtils::invalid_request_data_format(err_msg));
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
            // let err_msg = format!("failed to create Latitude: '{}'", e);
            ErrorHandlingUtils::invalid_request_data(Some(Box::new(e)))
        })?;
        let longitude = Longitude::new(raw_longitude).map_err(|e| {
            // let err_msg = format!("failed to create Longitude: '{}'", e);
            ErrorHandlingUtils::invalid_request_data(Some(Box::new(e)))
        })?;
        let coordinates = Coordinates::new(latitude, longitude);
        Ok(LocationCreationData::new(request.address, coordinates))
    }

    pub fn new(address: String, coordinates: Coordinates) -> Self {
        Self {
            address,
            coordinates,
        }
    }
}
