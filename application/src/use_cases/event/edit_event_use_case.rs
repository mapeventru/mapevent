use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    dto::{commands::event::OptionalEventCreationData, requests::event::EventEditRequest},
    entities::identifiers::{EventID, Identifier},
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

// #[async_trait]
// impl<'a, 'b, ID, R, L> AbstractUseCase<Event<ID>, EventID<ID>>
//     for EditEventUseCase<'a, 'b, ID, R, L>
// where
//     ID: Identifier,
//     R: EventRepository<ID>,
//     L: Logger,
// {
//     async fn execute(
//         &self,
//         request_id: Uuid,
//         updated_event: Event<ID>,
//     ) -> Result<EventID<ID>, ApiError> {
//         self.logger.info(
//             request_id,
//             &format!("Event[{:?}] edit request", updated_event.get_id()),
//         );
//         if updated_event.get_title().is_empty() {
//             let err_msg = "Failed to edit event: title must not be empty";
//             self.logger.warn(request_id, err_msg);
//             return Err(ErrorHandlingUtils::client_error(err_msg, None));
//         }
//         if updated_event.get_description().is_empty() {
//             let err_msg = "Failed to edit event: description must not be empty";
//             self.logger.warn(request_id, err_msg);
//             return Err(ErrorHandlingUtils::client_error(err_msg, None));
//         }
//         if updated_event.get_start_datetime() > updated_event.get_end_datetime() {
//             let err_msg = format!(
//                 "Failed to edit event: start_datetime: {} can't be after end_datetime: {}",
//                 updated_event.get_start_datetime(),
//                 updated_event.get_end_datetime()
//             );
//             self.logger.warn(request_id, &err_msg);
//             return Err(ErrorHandlingUtils::client_error(&err_msg, None));
//         }
//         if updated_event.get_image_path().is_empty() {
//             let err_msg = "Failed to edit event: path to image must not be empty";
//             self.logger.warn(request_id, err_msg);
//             return Err(ErrorHandlingUtils::client_error(err_msg, None));
//         }
//         let edit_result = self.repository.update(&updated_event).await;
//         match edit_result {
//             Ok(id) => {
//                 self.logger
//                     .info(request_id, &format!("Event[{:?}] edited successfully", id));
//                 Ok(id)
//             }
//             Err(e) => {
//                 let err_msg = format!("Failed to edit Event[{:?}]: {}", updated_event.get_id(), e);
//                 self.logger.warn(request_id, &err_msg);
//                 Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
//             }
//         }
//     }
// }

#[async_trait]
impl<'a, 'b, ID, R, L> AbstractUseCase<(EventID<ID>, EventEditRequest), EventID<ID>>
    for EditEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    async fn execute(
        &self,
        request_id: Uuid,
        (event_id, edit_request): (EventID<ID>, EventEditRequest),
    ) -> Result<EventID<ID>, ApiError> {
        let edit_data: OptionalEventCreationData<ID> =
            match OptionalEventCreationData::from_request(edit_request) {
                Ok(command) => command,
                Err(e) => {
                    let err_msg = format!("Failed to parse edit_request: '{}'", e.message);
                    self.logger.warn(request_id, &err_msg);
                    return Err(ErrorHandlingUtils::client_error(
                        &err_msg,
                        Some(Box::new(e)),
                    ));
                }
            };
        self.logger.info(
            request_id,
            &format!("Event[{:?}] edit request", event_id.inner()),
        );
        let search_result = self.repository.find_by_id(event_id).await;
        let mut event = match search_result {
            Ok(Some(event)) => event,
            _ => {
                let err_msg = "Failed to find event for edit";
                self.logger.warn(request_id, err_msg);
                return Err(ErrorHandlingUtils::client_error(err_msg, None));
            }
        };
        if let Some(new_title) = edit_data.title {
            event.set_title(new_title);
        }
        if let Some(new_description) = edit_data.description {
            if new_description.is_empty() {
                let err_msg = "Failed to edit event: description must not be empty";
                self.logger.warn(request_id, err_msg);
                return Err(ErrorHandlingUtils::client_error(err_msg, None));
            }
            event.set_description(new_description);
        }
        if let Some(new_start_datetime) = edit_data.start_datetime {
            event.set_start_datetime(new_start_datetime);
        }
        if let Some(new_end_datetime) = edit_data.end_datetime {
            event.set_end_datetime(new_end_datetime);
        }
        if event.get_start_datetime() > event.get_end_datetime() {
            let err_msg = format!(
                "Failed to edit event: start_datetime: {} can't be after end_datetime: {}",
                event.get_start_datetime(),
                event.get_end_datetime()
            );
            self.logger.warn(request_id, &err_msg);
            return Err(ErrorHandlingUtils::client_error(&err_msg, None));
        }
        if let Some(new_image_path) = edit_data.image_path {
            if new_image_path.is_empty() {
                let err_msg = "Failed to edit event: path to image must not be empty";
                self.logger.warn(request_id, err_msg);
                return Err(ErrorHandlingUtils::client_error(err_msg, None));
            }
            event.set_image_path(new_image_path);
        }
        let edit_result = self.repository.update(&event).await;
        match edit_result {
            Ok(id) => {
                self.logger
                    .info(request_id, &format!("Event[{:?}] edited successfully", id));
                Ok(id)
            }
            Err(e) => {
                let err_msg = format!("Failed to edit Event[{:?}]: {}", event.get_id(), e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
