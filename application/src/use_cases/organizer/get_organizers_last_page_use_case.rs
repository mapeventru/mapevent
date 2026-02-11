use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::identifiers::Identifier,
    errors::{ApiError, ErrorHandlingUtils},
    repositories::organizer_repository::OrganizerRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct GetOrganizersLastPageUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: OrganizerRepository<ID>,
    L: Logger,
{
    event_repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID, R, L> GetOrganizersLastPageUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: OrganizerRepository<ID>,
    L: Logger,
{
    pub fn new(event_repository: &'a R, logger: &'b L) -> Self {
        GetOrganizersLastPageUseCase {
            event_repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID, R, L> AbstractUseCase<(u64, u64), u64>
    for GetOrganizersLastPageUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: OrganizerRepository<ID>,
    L: Logger,
{
    async fn execute(
        &self,
        request_id: Uuid,
        (page_size, max_page_size): (u64, u64),
    ) -> Result<u64, ApiError> {
        let page_size = u64::min(page_size, max_page_size);
        let result_organizers = self.event_repository.get_last_page_number(page_size).await;
        match result_organizers {
            Ok(last_page_number) => Ok(last_page_number),
            Err(e) => {
                let err_msg = format!("Failed to get last_page_number: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
