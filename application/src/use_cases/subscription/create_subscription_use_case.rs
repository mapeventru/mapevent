use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    dto::{
        commands::subscription::SubscriptionCreationData,
        requests::subscription::SubscriptionCreationRequest,
    },
    entities::identifiers::{Identifier, SubscriptionID, UserID},
    errors::{ApiError, ErrorHandlingUtils},
    repositories::subscription_repository::SubscriptionRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct CreateSubscriptionUseCase<
    'a,
    'b,
    ID: Identifier,
    R: SubscriptionRepository<ID>,
    L: Logger,
> {
    repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, R: SubscriptionRepository<ID>, L: Logger>
    CreateSubscriptionUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        CreateSubscriptionUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: SubscriptionRepository<ID>, L: Logger>
    AbstractUseCase<(SubscriptionCreationRequest, UserID<ID>, UserID<ID>), SubscriptionID<ID>>
    for CreateSubscriptionUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        (creation_request, operator_id, user_id): (
            SubscriptionCreationRequest,
            UserID<ID>,
            UserID<ID>,
        ),
    ) -> Result<SubscriptionID<ID>, ApiError> {
        self.logger
            .info(request_id, "Subscription creation request");
        let creation_data: SubscriptionCreationData<ID> =
            match SubscriptionCreationData::from_request(creation_request) {
                Ok(command) => command,
                Err(e) => {
                    let err_msg = format!("Failed to parse creation_request: '{}'", e.message);
                    self.logger.warn(request_id, &err_msg);
                    return Err(ErrorHandlingUtils::client_error(
                        &err_msg,
                        Some(Box::new(e)),
                    ));
                }
            };
        if operator_id != user_id {
            let err_msg = "Failed to create subscription for another user";
            self.logger.warn(request_id, err_msg);
            return Err(ErrorHandlingUtils::forbidden_error(err_msg));
        }
        let creation_result = self.repository.create(creation_data).await;
        match creation_result {
            Ok(subscription_id) => {
                self.logger.info(
                    request_id,
                    &format!(
                        "Subscription[{:?}] was created successfully",
                        subscription_id
                    ),
                );
                Ok(subscription_id)
            }
            Err(e) => {
                let err_msg = format!("Failed to create Subscription: '{}'", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
