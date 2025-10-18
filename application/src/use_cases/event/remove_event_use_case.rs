use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::{
        identifiers::{EventID, Identifier},
        user::UserRole,
    },
    errors::{ApiError, ErrorHandlingUtils},
    repositories::event_repository::EventRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct RemoveEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID, R, L> RemoveEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        RemoveEventUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID, R, L> AbstractUseCase<(UserRole, EventID<ID>), EventID<ID>>
    for RemoveEventUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    async fn execute(
        &self,
        request_id: Uuid,
        (user_role, event_id): (UserRole, EventID<ID>),
    ) -> Result<EventID<ID>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Event[{:?}] removal request", event_id),
        );
        if user_role < UserRole::Moderator {
            let err_msg = "Failed to remove event: not a moderator";
            self.logger.warn(request_id, err_msg);
            return Err(ErrorHandlingUtils::forbidden_error(err_msg));
        }
        let removal_result = self.repository.delete(event_id.clone()).await;
        match removal_result {
            Ok(id) => {
                self.logger
                    .info(request_id, &format!("Event[{:?}] has been removed", id));
                Ok(id)
            }
            Err(e) => {
                let err_msg = format!("Failed to remove Event[{:?}]: {}", event_id, e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
