use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::entities::identifiers::Identifier;
use domain::entities::organizer::Organizer;
use domain::entities::pagination::{
    PaginationRequest, PaginationRequestSanitized, PaginationResponse,
};
use domain::{
    errors::{ApiError, ErrorHandlingUtils},
    repositories::organizer_repository::OrganizerRepository,
};
use serde::{Deserialize, Serialize};
use std::marker::PhantomData;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct OrganizerSearchRequest {
    pub name: String,
    pub pagination: PaginationRequest,
}

#[derive(Debug, Serialize)]
pub struct OrganizerSearchResult<ID: Identifier> {
    pub organizers: Vec<Organizer<ID>>,
    pub page_size: u64,
}

#[derive(Debug, Serialize)]
pub struct OrganizerSearchResponse<ID: Identifier> {
    pub organizers: Vec<Organizer<ID>>,
    pub pagination: PaginationResponse,
}

pub struct SearchOrganizersUseCase<'a, 'b, ID: Identifier, R: OrganizerRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: OrganizerRepository<ID>, L: Logger>
    SearchOrganizersUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        SearchOrganizersUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: OrganizerRepository<ID>, L: Logger>
    AbstractUseCase<(OrganizerSearchRequest, u64), Vec<Organizer<ID>>>
    for SearchOrganizersUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        (search_request, max_page_size): (OrganizerSearchRequest, u64),
    ) -> Result<Vec<Organizer<ID>>, ApiError> {
        let OrganizerSearchRequest { name, pagination } = search_request;
        self.logger.info(
            request_id,
            &format!("Organizers search request: '{:.64}'", name),
        );
        if name.len() > 64 {
            let err_msg = format!("Name is too long: length={}", name.len());
            self.logger.warn(request_id, &err_msg);
            return Err(ErrorHandlingUtils::application_error(&err_msg, None));
        }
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
        let search_result = self.repository.search(&name, pagination_sanitized).await;
        match search_result {
            Ok(organizers) => {
                if organizers.len() > 0 {
                    self.logger
                        .info(request_id, &format!("Organizers has been found"));
                } else {
                    self.logger
                        .info(request_id, &format!("Organizers hasn't been found"));
                }
                // let search_result = OrganizerSearchResult {
                //     organizers,
                //     page_size,
                // };
                // Ok(search_result)
                Ok(organizers)
            }
            Err(e) => {
                let err_msg = format!("Failed to find Organizer: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
