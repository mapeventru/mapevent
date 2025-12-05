use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use chrono::Utc;
use domain::{
    dto::{commands::user::OptionalUserCreationData, requests::user::UserEditRequest},
    entities::{
        identifiers::{Identifier, UserID},
        user::{User, UserRole},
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

fn update_user_role<ID: Identifier>(
    user: &mut User<ID>,
    new_role: UserRole,
    operator_role: UserRole,
) -> Result<(), ApiError> {
    if operator_role < UserRole::Moderator {
        let err_msg = "current role doesn't allow role changes";
        let e = ErrorHandlingUtils::forbidden_error(err_msg);
        return Err(e);
    }
    user.set_role(new_role);
    Ok(())
}

fn update_user_non_privileged<ID: Identifier>(
    user: &mut User<ID>,
    edit_data: OptionalUserCreationData<ID>,
) {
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
}

fn update_user<ID: Identifier>(
    user: &mut User<ID>,
    edit_data: OptionalUserCreationData<ID>,
    operator_role: UserRole,
) -> Result<(), ApiError> {
    if let Some(new_role) = edit_data.role.clone() {
        update_user_role(user, new_role, operator_role)?;
    }
    update_user_non_privileged(user, edit_data);
    Ok(())
}

fn check_operator_role<ID: Identifier>(
    operator_role: UserRole,
    operator_id: UserID<ID>,
    user_id: UserID<ID>,
) -> Result<(), ApiError> {
    if operator_role < UserRole::Moderator && operator_id != user_id {
        return Err(ErrorHandlingUtils::forbidden_error(
            "Failed to edit user: not a moderator",
        ));
    }
    Ok(())
}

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
                    self.logger.warn(request_id, &e.message);
                    return Err(e);
                }
            };
        self.logger.info(
            request_id,
            &format!("User[{:?}] edit request", user_id.inner()),
        );
        check_operator_role(operator_role, operator_id, user_id.clone())?;
        let search_result = self.repository.find_by_id(user_id.clone()).await;
        let mut user = match search_result {
            Ok(Some(user)) => user,
            _ => {
                let err_msg = "Failed to find user for edit";
                self.logger.warn(request_id, err_msg);
                return Err(ErrorHandlingUtils::client_error(err_msg, None));
            }
        };
        update_user(&mut user, edit_data, operator_role)?;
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
