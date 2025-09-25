use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::{
        event::Event,
        identifiers::{EventID, Identifier},
    },
    errors::{ApiError, ErrorHandlingUtils},
    repositories::event_repository::EventRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct EditEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID, R, L> EditEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        EditEventUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID, R, L> AbstractUseCase<Event<ID>, EventID<ID>>
    for EditEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    async fn execute(
        &self,
        request_id: Uuid,
        updated_event: Event<ID>,
    ) -> Result<EventID<ID>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Event[{:?}] edit request", updated_event.get_id()),
        );
        if updated_event.get_title().is_empty() {
            let err_msg = "Failed to edit event: title must not be empty";
            self.logger.warn(request_id, err_msg);
            return Err(ErrorHandlingUtils::client_error(err_msg, None));
        }
        if updated_event.get_description().is_empty() {
            let err_msg = "Failed to edit event: description must not be empty";
            self.logger.warn(request_id, err_msg);
            return Err(ErrorHandlingUtils::client_error(err_msg, None));
        }
        if updated_event.get_start_datetime() > updated_event.get_end_datetime() {
            let err_msg = format!(
                "Failed to edit event: start_datetime: {} can't be after end_datetime: {}",
                updated_event.get_start_datetime(),
                updated_event.get_end_datetime()
            );
            self.logger.warn(request_id, &err_msg);
            return Err(ErrorHandlingUtils::client_error(&err_msg, None));
        }
        if updated_event.get_image_path().is_empty() {
            let err_msg = "Failed to edit event: path to image must not be empty";
            self.logger.warn(request_id, err_msg);
            return Err(ErrorHandlingUtils::client_error(err_msg, None));
        }
        let edit_result = self.repository.update(&updated_event).await;
        match edit_result {
            Ok(id) => {
                self.logger
                    .info(request_id, &format!("Event[{:?}] edited successfully", id));
                Ok(id)
            }
            Err(e) => {
                let err_msg = format!("Failed to edit Event[{:?}]: {}", updated_event.get_id(), e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
