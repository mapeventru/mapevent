use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::{
        identifiers::{Identifier, UserID},
        user::UserRole,
    },
    errors::{ApiError, ErrorHandlingUtils},
    repositories::user_repository::UserRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct RemoveUserUseCase<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> RemoveUserUseCase<'a, 'b, ID, R, L> {
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        RemoveUserUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger>
    AbstractUseCase<(UserID<ID>, UserRole, UserID<ID>), UserID<ID>>
    for RemoveUserUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        (operator_id, user_role, user_id): (UserID<ID>, UserRole, UserID<ID>),
    ) -> Result<UserID<ID>, ApiError> {
        self.logger
            .info(request_id, &format!("User[{:?}] removal request", user_id));
        if user_role < UserRole::Moderator && operator_id != user_id {
            let err_msg = "Failed to remove event: not a moderator";
            self.logger.warn(request_id, err_msg);
            return Err(ErrorHandlingUtils::forbidden_error(err_msg));
        }
        let removal_result = self.repository.delete(user_id.clone()).await;
        match removal_result {
            Ok(id) => {
                self.logger
                    .info(request_id, &format!("User[{:?}] has been removed", id));
                Ok(id)
            }
            Err(e) => {
                let err_msg = format!("Failed to remove User[{:?}]: {}", user_id, e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
