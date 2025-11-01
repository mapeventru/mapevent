use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::entities::identifiers::Identifier;
use domain::entities::location::Location;
use domain::entities::pagination::{
    PaginationRequest, PaginationRequestSanitized, PaginationResponse,
};
use domain::{
    errors::{ApiError, ErrorHandlingUtils},
    repositories::location_repository::LocationRepository,
};
use serde::{Deserialize, Serialize};
use std::marker::PhantomData;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct LocationSearchRequest {
    pub address: String,
    pub pagination: PaginationRequest,
}

#[derive(Debug, Serialize)]
pub struct LocationSearchResponse<ID: Identifier> {
    pub locations: Vec<Location<ID>>,
    pub pagination: PaginationResponse,
}

// #[derive(Clone, Debug, Serialize)]
// pub struct LocationSearchResult<ID: Identifier> {
//     pub locations: Vec<Location<ID>>,
//     pub page_size: u64,
// }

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
    AbstractUseCase<(LocationSearchRequest, u64), Vec<Location<ID>>>
    for SearchLocationsUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        (search_request, max_page_size): (LocationSearchRequest, u64),
    ) -> Result<Vec<Location<ID>>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Locations search request: '{:.64}'", search_request.address),
        );
        if search_request.address.len() > 64 {
            let err_msg = format!(
                "Address is too long: length={}",
                search_request.address.len()
            );
            self.logger.warn(request_id, &err_msg);
            return Err(ErrorHandlingUtils::application_error(&err_msg, None));
        }
        let LocationSearchRequest {
            address,
            pagination,
        } = search_request;
        let pagination_sanitized = match PaginationRequestSanitized::new(pagination, max_page_size)
        {
            Ok(pagination) => pagination,
            Err(e) => {
                let err_msg = format!("Failed to search events: {}", e);
                self.logger.warn(request_id, &err_msg);
                return Err(ErrorHandlingUtils::client_error(&err_msg, None));
            }
        };
        // let page_size = pagination_sanitized.get_page_size();
        let search_result = self.repository.search(&address, pagination_sanitized).await;
        match search_result {
            Ok(locations) => {
                if locations.len() > 0 {
                    self.logger
                        .info(request_id, &format!("Locations has been found"));
                } else {
                    self.logger
                        .info(request_id, &format!("Locations hasn't been found"));
                }
                // let search_result = LocationSearchResult {
                //     locations,
                //     page_size,
                // };
                // Ok(search_result)
                Ok(locations)
            }
            Err(e) => {
                let err_msg = format!("Failed to find Locations: '{}'", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
