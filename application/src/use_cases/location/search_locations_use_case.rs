use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::entities::identifiers::Identifier;
use domain::entities::location::Location;
use domain::{
    errors::{ApiError, ErrorHandlingUtils},
    repositories::location_repository::LocationRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct SearchLocationsUseCase<'a, 'b, ID: Identifier, R: LocationRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: LocationRepository<ID>, L: Logger>
    SearchLocationsUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        SearchLocationsUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: LocationRepository<ID>, L: Logger>
    AbstractUseCase<(String, usize, usize, usize), Vec<Location<ID>>>
    for SearchLocationsUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        (address, page_number, page_size, max_page_size): (String, usize, usize, usize),
    ) -> Result<Vec<Location<ID>>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Locations search request: '{:.64}'", address),
        );
        if address.len() > 64 {
            let err_msg = format!("Address is too long: length={}", address.len());
            self.logger.warn(request_id, &err_msg);
            return Err(ErrorHandlingUtils::application_error(&err_msg, None));
        }
        let page_size = usize::max(page_size, max_page_size);
        let search_result = self
            .repository
            .search(&address, page_number, page_size)
            .await;
        match search_result {
            Ok(found) => {
                if found.len() > 0 {
                    self.logger
                        .info(request_id, &format!("Locations has been found"));
                } else {
                    self.logger
                        .info(request_id, &format!("Locations hasn't been found"));
                }
                Ok(found)
            }
            Err(e) => {
                let err_msg = format!("Failed to find Locations: '{}'", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
