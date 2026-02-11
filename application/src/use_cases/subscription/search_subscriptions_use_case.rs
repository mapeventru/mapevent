use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::{
        identifiers::{Identifier, UserID},
        pagination::{PaginationRequest, PaginationRequestSanitized, PaginationResponse},
        subscription::Subscription,
        user::UserRole,
    },
    errors::{ApiError, ErrorHandlingUtils},
    repositories::subscription_repository::SubscriptionRepository,
};
use serde::{Deserialize, Serialize};
use std::marker::PhantomData;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct SubscriptionSearchRequest<ID: Identifier> {
    pub user_id: UserID<ID>,
    pub pagination: PaginationRequest,
}

#[derive(Debug, Serialize)]
pub struct SubscriptionSearchResponse<ID: Identifier> {
    pub subscriptions: Vec<Subscription<ID>>,
    pub pagination: PaginationResponse,
}

// #[derive(Clone, Debug, Serialize)]
// pub struct SubscriptionSearchResult<ID: Identifier> {
//     pub subscriptions: Vec<Subscription<ID>>,
//     pub pagination_response: PaginationResponse,
// }

pub struct SearchSubscriptionsUseCase<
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
    SearchSubscriptionsUseCase<'a, 'b, ID, R, L>
{
    pub fn new(repository: &'a R, logger: &'b L) -> Self {
        SearchSubscriptionsUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, R: SubscriptionRepository<ID>, L: Logger>
    AbstractUseCase<
        (SubscriptionSearchRequest<ID>, UserRole, UserID<ID>, u64),
        Vec<Subscription<ID>>,
    > for SearchSubscriptionsUseCase<'a, 'b, ID, R, L>
{
    async fn execute(
        &self,
        request_id: Uuid,
        (request, operator_role, operator_id, max_page_size): (
            SubscriptionSearchRequest<ID>,
            UserRole,
            UserID<ID>,
            u64,
        ),
    ) -> Result<Vec<Subscription<ID>>, ApiError> {
        let SubscriptionSearchRequest {
            user_id,
            pagination,
        } = request;
        self.logger.info(
            request_id,
            &format!("Subscription search request for UserID: {:?}", user_id),
        );
        let pagination_sanitized = match PaginationRequestSanitized::new(pagination, max_page_size)
        {
            Ok(pagination) => pagination,
            Err(e) => {
                let err_msg = format!("Failed to search events: {}", e);
                self.logger.warn(request_id, &err_msg);
                return Err(ErrorHandlingUtils::client_error(&err_msg, None));
            }
        };
        // let page_size = pagination_sanitized.get_page_size();
        if operator_id != user_id && operator_role < UserRole::Moderator {
            let err_msg = "Failed to find subscriptions of another user";
            self.logger.warn(request_id, err_msg);
            return Err(ErrorHandlingUtils::forbidden_error(err_msg));
        }
        let result_subscriptions = self
            .repository
            .find_by_user_id(user_id.clone(), pagination_sanitized)
            .await;
        match result_subscriptions {
            Ok(subscriptions) => {
                self.logger.info(
                    request_id,
                    &format!(
                        "Successful search of subscriptions (UserID: {:?}): {:?}",
                        user_id, subscriptions
                    ),
                );
                // let results: SubscriptionSearchResult<ID> = SubscriptionSearchResult {
                //     subscriptions,
                //     page_size,
                // };
                // Ok(results)
                Ok(subscriptions)
            }
            Err(e) => {
                let err_msg = format!(
                    "Failed to search subscriptions (UserID: {:?}): {}",
                    user_id, e
                );
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
