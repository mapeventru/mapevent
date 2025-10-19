use crate::logging::logger::Logger;
use crate::use_cases::interfaces::AbstractUseCase;
use async_trait::async_trait;
use domain::entities::identifiers::{Identifier, UserID};
use domain::entities::user::{User, UserRole};
use domain::{
    errors::{ApiError, ErrorHandlingUtils},
    repositories::user_repository::UserRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct FindUserUseCase<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> FindUserUseCase<'a, 'b, ID, R, L> {
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        FindUserUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger>
    AbstractUseCase<(UserID<ID>, UserRole, UserID<ID>), Option<User<ID>>>
    for FindUserUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        (operator_id, user_role, user_id): (UserID<ID>, UserRole, UserID<ID>),
    ) -> Result<Option<User<ID>>, ApiError> {
        self.logger
            .info(request_id, &format!("User[{:?}] find request", user_id));
        if operator_id != user_id && user_role < UserRole::Moderator {
            let err_msg = "Failed to find user: not a moderator";
            self.logger.warn(request_id, err_msg);
            return Err(ErrorHandlingUtils::forbidden_error(err_msg));
        }
        let find_result = self.repository.find_by_id(user_id.clone()).await;
        match find_result {
            Ok(found) => {
                if found.is_some() {
                    self.logger
                        .info(request_id, &format!("User[{:?}] has been found", user_id));
                } else {
                    self.logger.info(
                        request_id,
                        &format!("User[{:?}] hasn't been found", user_id),
                    );
                }
                Ok(found)
            }
            Err(e) => {
                let err_msg = format!("Failed to find User[{:?}]: {}", user_id, e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
