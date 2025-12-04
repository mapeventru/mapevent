use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use chrono::Utc;
use domain::{
    dto::{commands::user::OptionalUserCreationData, requests::user::UserEditRequest},
    entities::{
        identifiers::{Identifier, UserID},
        user::UserRole,
    },
};
use domain::{
    errors::{ApiError, ErrorHandlingUtils},
    repositories::user_repository::UserRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct EditUserUseCase<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> EditUserUseCase<'a, 'b, ID, R, L> {
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        EditUserUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

// #[async_trait]
// impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger> AbstractUseCase<User<ID>, UserID<ID>>
//     for EditUserUseCase<'a, 'b, ID, R, L>
// {
//     async fn execute(
//         &self,
//         request_id: Uuid,
//         updated_user: User<ID>,
//     ) -> Result<UserID<ID>, ApiError> {
//         self.logger.info(
//             request_id,
//             &format!("User[{:?}] edit request", updated_user.get_id()),
//         );
//         let edit_result = self.repository.update(&updated_user).await;
//         match edit_result {
//             Ok(user_id) => {
//                 self.logger.info(
//                     request_id,
//                     &format!("User[{:?}] edited successfully", user_id),
//                 );
//                 Ok(user_id)
//             }
//             Err(e) => {
//                 let err_msg = format!("Failed to edit user[{:?}]: {}", updated_user.get_id(), e);
//                 self.logger.warn(request_id, &err_msg);
//                 Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
//             }
//         }
//     }
// }

#[async_trait]
impl<'a, 'b, ID: Identifier, R: UserRepository<ID>, L: Logger>
    AbstractUseCase<(UserID<ID>, UserRole, UserID<ID>, UserEditRequest), UserID<ID>>
    for EditUserUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        (operator_id, operator_role, user_id, edit_request): (
            UserID<ID>,
            UserRole,
            UserID<ID>,
            UserEditRequest,
        ),
    ) -> Result<UserID<ID>, ApiError> {
        let edit_data: OptionalUserCreationData<ID> =
            match OptionalUserCreationData::from_request(edit_request) {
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
            &format!("User[{:?}] edit request", user_id.inner()),
        );
        if operator_role < UserRole::Moderator && operator_id != user_id {
            let err_msg = "Failed to edit user: not a moderator";
            self.logger.warn(request_id, err_msg);
            return Err(ErrorHandlingUtils::forbidden_error(err_msg));
        }
        let search_result = self.repository.find_by_id(user_id.clone()).await;
        let mut user = match search_result {
            Ok(Some(user)) => user,
            _ => {
                let err_msg = "Failed to find user for edit";
                self.logger.warn(request_id, err_msg);
                return Err(ErrorHandlingUtils::client_error(err_msg, None));
            }
        };
        if let Some(new_role) = edit_data.role {
            if operator_role < UserRole::Moderator {
                let err_msg = "current role doesn't allow role changes";
                let e = ErrorHandlingUtils::forbidden_error(err_msg);
                self.logger.warn(request_id, &e.message);
                return Err(e);
            }
            user.set_role(new_role);
        }
        if edit_data.first_name.is_some() ^ user.get_first_name().is_some() {
            user.set_first_name(edit_data.first_name);
        }
        if edit_data.last_name.is_some() ^ user.get_last_name().is_some() {
            user.set_last_name(edit_data.last_name);
        }
        if edit_data.phone.is_some() ^ user.get_phone().is_some() {
            user.set_phone(edit_data.phone);
        }
        if edit_data.email.is_some() ^ user.get_email().is_some() {
            user.set_email(edit_data.email);
        }
        if let Some(new_tg_account) = edit_data.tg_account {
            user.set_tg_account(new_tg_account);
        }
        // It's actually  hash
        let (password_hash, password_created) = match edit_data.password_hash {
            Some(password_hash) => (Some(password_hash), Some(Utc::now())),
            None => (None, None),
        };
        user.set_password_hash(password_hash, password_created);

        let edit_result = self.repository.update(&user).await;
        match edit_result {
            Ok(user_id) => {
                self.logger.info(
                    request_id,
                    &format!("User[{:?}] edited successfully", user_id),
                );
                Ok(user_id)
            }
            Err(e) => {
                let err_msg = format!("Failed to edit user[{:?}]: {}", user_id, e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
