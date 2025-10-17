use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::entities::identifiers::Identifier;
use domain::entities::organizer::Organizer;
use domain::{
    errors::{ApiError, ErrorHandlingUtils},
    repositories::organizer_repository::OrganizerRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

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
    AbstractUseCase<(String, usize, usize, usize), Vec<Organizer<ID>>>
    for SearchOrganizersUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        (name, page_number, page_size, max_page_size): (String, usize, usize, usize),
    ) -> Result<Vec<Organizer<ID>>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Organizers search request: '{:.64}'", name),
        );
        if name.len() > 64 {
            let err_msg = format!("Name is too long: length={}", name.len());
            self.logger.warn(request_id, &err_msg);
            return Err(ErrorHandlingUtils::application_error(&err_msg, None));
        }
        let page_size = usize::max(page_size, max_page_size);
        let search_result = self.repository.search(&name, page_number, page_size).await;
        match search_result {
            Ok(found) => {
                if found.len() > 0 {
                    self.logger
                        .info(request_id, &format!("Organizers has been found"));
                } else {
                    self.logger
                        .info(request_id, &format!("Organizers hasn't been found"));
                }
                Ok(found)
            }
            Err(e) => {
                let err_msg = format!("Failed to find Organizer: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
