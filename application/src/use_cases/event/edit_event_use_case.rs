use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::{
    dto::{commands::event::OptionalEventCreationData, requests::event::EventEditRequest},
    entities::
    {
        event::{Event, EventStatus},
        identifiers::{EventID, Identifier, UserID},
        user::UserRole,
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

fn update_event_description<ID: Identifier>(
    event: &mut Event<ID>,
    description: Option<String>,
) -> Result<(), ApiError> {
    if let Some(new_description) = description {
        if new_description.is_empty() {
            return Err(ErrorHandlingUtils::client_error(
                "Failed to edit event: description must not be empty",
                None,
            ));
        }
        event.set_description(new_description);
    }
    Ok(())
}

fn update_event_dates<ID: Identifier>(
    event: &mut Event<ID>,
    start_datetime: Option<DateTime<Utc>>,
    end_datetime: Option<DateTime<Utc>>,
) -> Result<(), ApiError> {
    if let Some(new_start_datetime) = start_datetime {
        event.set_start_datetime(new_start_datetime);
    }
    if let Some(new_end_datetime) = end_datetime {
        event.set_end_datetime(new_end_datetime);
    }
    if event.get_start_datetime() > event.get_end_datetime() {
        let err_msg = format!(
            "Failed to edit event: start_datetime: {} can't be after end_datetime: {}",
            event.get_start_datetime(),
            event.get_end_datetime()
        );
        return Err(ErrorHandlingUtils::client_error(&err_msg, None));
    }
    Ok(())
}

fn update_event_image_path<ID: Identifier>(
    event: &mut Event<ID>,
    image_path: Option<String>,
) -> Result<(), ApiError> {
    if let Some(new_image_path) = image_path {
        if new_image_path.is_empty() {
            return Err(ErrorHandlingUtils::client_error(
                "Failed to edit event: path to image must not be empty",
                None,
            ));
        }
        event.set_image_path(new_image_path);
    }
    Ok(())
}

fn update_event_non_privileged<ID: Identifier>(
    event: &mut Event<ID>,
    edit_data: OptionalEventCreationData<ID>,
) -> Result<(), ApiError> {
    if let Some(new_title) = edit_data.title {
        event.set_title(new_title);
    }
    if let Some(new_categories) = edit_data.category_ids {
        event.set_category_ids(new_categories);
    }
    if let Some(new_location_id) = edit_data.location_id {
        event.set_location_id(new_location_id);
    }
    if let Some(new_organizer_id) = edit_data.organizer_id {
        event.set_organizer_id(new_organizer_id);
    }
    if let Some(new_coordinates) = edit_data.coordinates {
        event.set_coordinates(new_coordinates);
    }
    update_event_description(event, edit_data.description)?;
    update_event_dates(event, edit_data.start_datetime, edit_data.end_datetime)?;
    update_event_image_path(event, edit_data.image_path)
}

fn update_event_status<ID: Identifier>(
    event: &mut Event<ID>,
    new_status: EventStatus,
    user_role: UserRole,
) -> Result<(), ApiError> {
    if new_status == EventStatus::Published && user_role < UserRole::Moderator {
        return Err(ErrorHandlingUtils::forbidden_error(
            "Failed to change event status: not a moderator",
        ));
    }
    event.set_status(new_status);
    Ok(())
}

fn update_event<ID: Identifier>(
    event: &mut Event<ID>,
    edit_data: OptionalEventCreationData<ID>,
    user_role: UserRole,
) -> Result<(), ApiError> {
    if let Some(new_status) = edit_data.status.clone() {
        update_event_status(event, new_status, user_role)?;
    } else {
        event.set_status(EventStatus::OnModeration);
    }
    update_event_non_privileged(event, edit_data)
}

fn check_user_role<ID: Identifier>(
    user_role: UserRole,
    user_id: UserID<ID>,
    event: &Event<ID>,
) -> Result<(), ApiError> {
    if user_role < UserRole::Moderator && user_id != *event.get_user_id() {
        let err_msg = format!(
            "Failed to edit event: user[{:?}] nor moderator nor creator of the event[{:?}]",
            user_id,
            *event.get_user_id()
        );
        return Err(ErrorHandlingUtils::forbidden_error(err_msg.as_str()));
    }
    Ok(())
}

#[async_trait]
impl<'a, 'b, ID, R, L>
    AbstractUseCase<(UserRole, UserID<ID>, EventID<ID>, EventEditRequest), EventID<ID>>
    for EditEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    async fn execute(
        &self,
        request_id: Uuid,
        (user_role, user_id, event_id, edit_request): (
            UserRole,
            UserID<ID>,
            EventID<ID>,
            EventEditRequest,
        ),
    ) -> Result<EventID<ID>, ApiError> {
        let edit_data: OptionalEventCreationData<ID> =
            match OptionalEventCreationData::from_request(edit_request) {
                Ok(command) => command,
                Err(e) => {
                    self.logger.warn(request_id, &e.message);
                    return Err(e);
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
        check_user_role(user_role, user_id, &event)?;
        update_event(&mut event, edit_data, user_role)?;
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
