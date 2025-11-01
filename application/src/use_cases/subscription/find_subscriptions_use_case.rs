use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::{
        identifiers::{Identifier, SubscriptionID, UserID},
        subscription::Subscription,
        user::UserRole,
    },
    errors::{ApiError, ErrorHandlingUtils},
    repositories::subscription_repository::SubscriptionRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct FindSubscriptionUseCase<'a, 'b, ID: Identifier, R: SubscriptionRepository<ID>, L: Logger>
{
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: SubscriptionRepository<ID>, L: Logger>
    FindSubscriptionUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        FindSubscriptionUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: SubscriptionRepository<ID>, L: Logger>
    AbstractUseCase<
        (SubscriptionID<ID>, UserRole, UserID<ID>, UserID<ID>),
        Option<Subscription<ID>>,
    > for FindSubscriptionUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        (subscription_id, operator_role, operator_id, user_id): (
            SubscriptionID<ID>,
            UserRole,
            UserID<ID>,
            UserID<ID>,
        ),
    ) -> Result<Option<Subscription<ID>>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Subscription[{:?}] find request", subscription_id),
        );
        if operator_id != user_id && operator_role < UserRole::Moderator {
            let err_msg = "Failed to find subscription of another user";
            self.logger.warn(request_id, err_msg);
            return Err(ErrorHandlingUtils::forbidden_error(err_msg));
        }
        let find_result = self.repository.find_by_id(subscription_id.clone()).await;
        match find_result {
            Ok(found) => {
                if found.is_some() {
                    self.logger.info(
                        request_id,
                        &format!("Subscription[{:?}] has been found", subscription_id),
                    );
                } else {
                    self.logger.info(
                        request_id,
                        &format!("Subscription[{:?}] hasn't been found", subscription_id),
                    );
                }
                Ok(found)
            }
            Err(e) => {
                let err_msg = format!("Failed to find Subscription[{:?}]: {}", subscription_id, e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
