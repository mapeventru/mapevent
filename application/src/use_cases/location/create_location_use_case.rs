use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::entities::identifiers::{Identifier, LocationID};
use domain::entities::user::{User, UserRole};
use domain::{
    dto::{commands::location::LocationCreationData, requests::location::LocationCreationRequest},
    errors::{ApiError, ErrorHandlingUtils},
    repositories::location_repository::LocationRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct LocationCreationPolicy;

impl LocationCreationPolicy {
    pub fn can_create_location<ID: Identifier>(user: &User<ID>, min_rating: u32) -> bool {
        match user.get_role() {
            UserRole::AdAgent | UserRole::Moderator | UserRole::System => true,
            UserRole::Default => user.get_rating() >= min_rating,
        }
    }
}

pub struct CreateLocationUseCase<'a, 'b, ID: Identifier, R: LocationRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: LocationRepository<ID>, L: Logger>
    CreateLocationUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        CreateLocationUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: LocationRepository<ID>, L: Logger>
    AbstractUseCase<(LocationCreationRequest, User<ID>, u32), LocationID<ID>>
    for CreateLocationUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        (request, user, min_rating): (LocationCreationRequest, User<ID>, u32),
    ) -> Result<LocationID<ID>, ApiError> {
        self.logger.info(request_id, "Location creation request");
        let location_creation_data = match LocationCreationData::from_request(request) {
            Ok(data) => data,
            Err(mut e) => {
                e.add_message_prefix("Failed to create Location");
                self.logger.warn(request_id, &e.get_error_message());
                return Err(e);
            }
        };
        if !LocationCreationPolicy::can_create_location(&user, min_rating) {
            let e = ErrorHandlingUtils::forbidden_error("user can't create new location");
            self.logger.warn(request_id, &e.get_error_message());
            return Err(e);
        }
        let creation_result = self.repository.create(location_creation_data).await;
        match creation_result {
            Ok(location_id) => {
                self.logger.info(
                    request_id,
                    &format!("Location[{:?}] was created successfully", location_id),
                );
                Ok(location_id)
            }
            Err(e) => {
                let err_msg = format!("Failed to create Location: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
