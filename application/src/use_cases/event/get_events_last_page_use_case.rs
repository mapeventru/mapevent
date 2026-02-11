use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::identifiers::Identifier,
    errors::{ApiError, ErrorHandlingUtils},
    repositories::event_repository::EventRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct GetEventsLastPageUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    event_repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID, R, L> GetEventsLastPageUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    pub fn new(event_repository: &'a R, logger: &'b L) -> Self {
        GetEventsLastPageUseCase {
            event_repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID, R, L> AbstractUseCase<(u64, u64), u64>
    for GetEventsLastPageUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    async fn execute(
        &self,
        request_id: Uuid,
        (page_size, max_page_size): (u64, u64),
    ) -> Result<u64, ApiError> {
        let page_size = u64::min(page_size, max_page_size);
        let result_events = self.event_repository.get_last_page_number(page_size).await;
        match result_events {
            Ok(last_page_number) => Ok(last_page_number),
            Err(e) => {
                let err_msg = format!("Failed to get last_page_number: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
