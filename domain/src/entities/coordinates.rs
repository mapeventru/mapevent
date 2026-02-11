use haversine;
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Error, Formatter};

use crate::errors::{ApiError, StatusCode};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Latitude(pub f64);

impl Latitude {
    pub fn new(raw_latitude: f64) -> Result<Self, ApiError> {
        if f64::abs(raw_latitude) > 90.0 {
            return Err(ApiError {
                code: StatusCode::InvalidRequestData,
                message: format!("Failed to parse latitude: '{}'", raw_latitude),
                error: None,
            });
        }
        Ok(Self(raw_latitude))
    }
}

#[derive(Debug)]
pub struct LatitudeCreationError {
    error_message: String,
}

impl LatitudeCreationError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for LatitudeCreationError {}

impl Display for LatitudeCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while creating Latitude instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Longitude(pub f64);

impl Longitude {
    pub fn new(raw_longitude: f64) -> Result<Self, ApiError> {
        if f64::abs(raw_longitude) > 180.0 {
            return Err(ApiError {
                code: StatusCode::InvalidRequestData,
                message: format!("Failed to parse longitude: '{}'", raw_longitude),
                error: None,
            });
        }
        Ok(Self(raw_longitude))
    }
}

#[derive(Debug)]
pub struct LongitudeCreationError {
    error_message: String,
}

impl LongitudeCreationError {
    pub fn new(error_message: &str) -> Self {
        Self {
            error_message: error_message.to_string(),
        }
    }
}

impl std::error::Error for LongitudeCreationError {}

impl Display for LongitudeCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        let message = format!(
            "A problem occurred while creating Longitude instance: {}",
            self.error_message
        );
        write!(f, "{}", message)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Coordinates {
    latitude: Latitude,
    longitude: Longitude,
}

impl Coordinates {
    pub fn new(latitude: Latitude, longitude: Longitude) -> Self {
        Self {
            latitude,
            longitude,
        }
    }
    pub fn get_latitude(&self) -> Latitude {
        self.latitude
    }
    pub fn get_longitude(&self) -> Longitude {
        self.longitude
    }

    pub fn find_linear_distance(p1: &Self, p2: &Self) -> f64 {
        f64::sqrt(
            f64::powi(p1.get_latitude().0 - p2.get_latitude().0, 2)
                + f64::powi(p1.get_longitude().0 - p2.get_longitude().0, 2),
        )
    }

    pub fn distance_km(&self, other: &Self) -> f64 {
        haversine::distance(
            haversine::Location {
                latitude: self.latitude.0,
                longitude: self.longitude.0,
            },
            haversine::Location {
                latitude: other.latitude.0,
                longitude: other.longitude.0,
            },
            haversine::Units::Kilometers,
        )
    }

    pub fn in_distance(&self, other: &Self, max_distance_km: f64) -> bool {
        // Coordinates::find_linear_distance(self, other) < max_distance_km
        self.distance_km(other) < max_distance_km
    }
}

impl Display for Coordinates {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(
            f,
            "coordinates has [latitude: {}; longitude: {}]",
            self.latitude.0, self.longitude.0
        )
    }
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn test_haversine_same() {
        let coord_a = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(45.0).unwrap());
        let coord_b = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(45.0).unwrap());
        let distance_km = coord_a.distance_km(&coord_b);
        assert_eq!(format!("{:.1}", distance_km), "0.0");
    }

    #[test]
    fn test_haversine_1_degree_longitude() {
        let coord_a = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(45.0).unwrap());
        let coord_b = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(46.0).unwrap());
        let distance_km = coord_a.distance_km(&coord_b);
        assert_eq!(format!("{:.1}", distance_km), "78.6");
    }

    #[test]
    fn test_haversine_1_degree_latitude() {
        let coord_a = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(45.0).unwrap());
        let coord_b = Coordinates::new(Latitude::new(46.0).unwrap(), Longitude::new(45.0).unwrap());
        let distance_km = coord_a.distance_km(&coord_b);
        assert_eq!(format!("{:.1}", distance_km), "111.2");
    }

    #[test]
    fn test_haversine_1_degree_both() {
        let coord_a = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(45.0).unwrap());
        let coord_b = Coordinates::new(Latitude::new(46.0).unwrap(), Longitude::new(46.0).unwrap());
        let distance_km = coord_a.distance_km(&coord_b);
        assert_eq!(format!("{:.1}", distance_km), "135.8");
    }
}
