use crate::errors::{ApiError, StatusCode};
use serde::{Deserialize, Serialize};
use std::{fmt::Debug, str::FromStr};

pub trait Random {
    fn random(rng: &mut ThreadRng) -> Self;
}

pub trait Identifier
where
    Self: Send
        + Sync
        + Debug
        + Clone
        + FromStr
        + ToString
        + Serialize
        + FromStr<Err: std::fmt::Display>
        + std::hash::Hash
        + Eq
        + Random,
{
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub struct UserID<ID: Identifier>(ID);
impl<ID: Identifier> UserID<ID> {
    pub fn new(id: ID) -> Self {
        Self(id)
    }
    pub fn inner(&self) -> &ID {
        &self.0
    }
}
impl<ID: Identifier> From<ID> for UserID<ID> {
    fn from(id: ID) -> Self {
        Self::new(id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub struct LocationID<ID: Identifier>(ID);
impl<ID: Identifier> LocationID<ID> {
    pub fn new(id: ID) -> Self {
        Self(id)
    }
    pub fn inner(&self) -> &ID {
        &self.0
    }
}
impl<ID: Identifier> From<ID> for LocationID<ID> {
    fn from(id: ID) -> Self {
        Self::new(id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub struct EventID<ID: Identifier>(ID);
impl<ID: Identifier> EventID<ID> {
    pub fn new(id: ID) -> Self {
        Self(id)
    }
    pub fn inner(&self) -> &ID {
        &self.0
    }
}
impl<ID: Identifier> From<ID> for EventID<ID> {
    fn from(id: ID) -> Self {
        Self::new(id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub struct SubscriptionID<ID: Identifier>(ID);
impl<ID: Identifier> SubscriptionID<ID> {
    pub fn new(id: ID) -> Self {
        Self(id)
    }
    pub fn inner(&self) -> &ID {
        &self.0
    }
}
impl<ID: Identifier> From<ID> for SubscriptionID<ID> {
    fn from(id: ID) -> Self {
        Self::new(id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub struct OrganizerID<ID: Identifier>(ID);
impl<ID: Identifier> OrganizerID<ID> {
    pub fn new(id: ID) -> Self {
        Self(id)
    }
    pub fn inner(&self) -> &ID {
        &self.0
    }
}
impl<ID: Identifier> From<ID> for OrganizerID<ID> {
    fn from(id: ID) -> Self {
        Self::new(id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub struct CategoryID<ID: Identifier>(ID);
impl<ID: Identifier> CategoryID<ID> {
    pub fn new(id: ID) -> Self {
        Self(id)
    }
    pub fn inner(&self) -> &ID {
        &self.0
    }
}

impl<ID: Identifier> From<ID> for CategoryID<ID> {
    fn from(id: ID) -> Self {
        Self::new(id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub struct RoleRequestID<ID: Identifier>(ID);
impl<ID: Identifier> RoleRequestID<ID> {
    pub fn new(id: ID) -> Self {
        Self(id)
    }
    pub fn inner(&self) -> &ID {
        &self.0
    }
}
impl<ID: Identifier> From<ID> for RoleRequestID<ID> {
    fn from(id: ID) -> Self {
        Self::new(id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub struct AdAgentRequestID<ID: Identifier>(ID);
impl<ID: Identifier> AdAgentRequestID<ID> {
    pub fn new(id: ID) -> Self {
        Self(id)
    }
    pub fn inner(&self) -> &ID {
        &self.0
    }
}
impl<ID: Identifier> From<ID> for AdAgentRequestID<ID> {
    fn from(id: ID) -> Self {
        Self::new(id)
    }
}

// FromStr impls below
impl<T: Identifier> FromStr for UserID<T>
where
    <T as FromStr>::Err: std::fmt::Display,
{
    type Err = ApiError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        T::from_str(s).map(UserID).map_err(|e| ApiError {
            code: StatusCode::InvalidRequestData,
            message: format!("Failed to parse UserID: '{}', err: {}", s, e),
            error: None,
        })
    }
}

impl<T: Identifier> FromStr for LocationID<T>
where
    <T as FromStr>::Err: std::fmt::Display,
{
    type Err = ApiError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        T::from_str(s).map(LocationID).map_err(|e| ApiError {
            code: StatusCode::InvalidRequestData,
            message: format!("Failed to parse LocationID: '{}', err: {}", s, e),
            error: None,
        })
    }
}

impl<T: Identifier> FromStr for EventID<T>
where
    <T as FromStr>::Err: std::fmt::Display,
{
    type Err = ApiError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        T::from_str(s).map(EventID).map_err(|e| ApiError {
            code: StatusCode::InvalidRequestData,
            message: format!("Failed to parse EventID: '{}', err: {}", s, e),
            error: None,
        })
    }
}

impl<T: Identifier> FromStr for OrganizerID<T>
where
    <T as FromStr>::Err: std::fmt::Display,
{
    type Err = ApiError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        T::from_str(s).map(OrganizerID).map_err(|e| ApiError {
            code: StatusCode::InvalidRequestData,
            message: format!("Failed to parse OrganizerID: '{}', err: {}", s, e),
            error: None,
        })
    }
}

impl<T: Identifier> FromStr for SubscriptionID<T>
where
    <T as FromStr>::Err: std::fmt::Display,
{
    type Err = ApiError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        T::from_str(s).map(SubscriptionID).map_err(|e| ApiError {
            code: StatusCode::InvalidRequestData,
            message: format!("Failed to parse SubscriptionID: '{}', err: {}", s, e),
            error: None,
        })
    }
}

impl<T: Identifier> FromStr for CategoryID<T>
where
    <T as FromStr>::Err: std::fmt::Display,
{
    type Err = ApiError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        T::from_str(s).map(CategoryID).map_err(|e| ApiError {
            code: StatusCode::InvalidRequestData,
            message: format!("Failed to parse CategoryID: '{}', err: {}", s, e),
            error: None,
        })
    }
}

impl<T: Identifier> FromStr for RoleRequestID<T>
where
    <T as FromStr>::Err: std::fmt::Display,
{
    type Err = ApiError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        T::from_str(s).map(RoleRequestID).map_err(|e| ApiError {
            code: StatusCode::InvalidRequestData,
            message: format!("Failed to parse RoleRequestID: '{}', err: {}", s, e),
            error: None,
        })
    }
}

impl<T: Identifier> FromStr for AdAgentRequestID<T>
where
    <T as FromStr>::Err: std::fmt::Display,
{
    type Err = ApiError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        T::from_str(s).map(AdAgentRequestID).map_err(|e| ApiError {
            code: StatusCode::InvalidRequestData,
            message: format!("Failed to parse AdAgentRequestID: '{}', err: {}", s, e),
            error: None,
        })
    }
}

// Dependent part
use rand::{distr::Alphanumeric, rngs::ThreadRng, Rng};
use wither::bson::oid::ObjectId;

impl Identifier for String {}
impl Random for String {
    fn random(rng: &mut ThreadRng) -> Self {
        rng.sample_iter(&Alphanumeric)
            .take(16)
            .map(char::from)
            .collect()
    }
}

impl Identifier for i32 {}
impl Random for i32 {
    fn random(rng: &mut ThreadRng) -> Self {
        rng.random_range(-1000..1000)
    }
}

impl Identifier for usize {}
impl Random for usize {
    fn random(rng: &mut ThreadRng) -> Self {
        rng.random_range(0..1000)
    }
}

impl Identifier for ObjectId {}
impl Random for ObjectId {
    fn random(rng: &mut ThreadRng) -> Self {
        let mut bytes = [0u8; 12];
        rng.fill(&mut bytes[..]);
        ObjectId::with_bytes(bytes)
    }
}
