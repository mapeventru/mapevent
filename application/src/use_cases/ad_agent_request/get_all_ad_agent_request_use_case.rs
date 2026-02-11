use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::{ad_agent_request::AdAgentRequest, identifiers::Identifier},
    errors::{ApiError, ErrorHandlingUtils},
    repositories::ad_agent_request_repository::AdAgentRequestRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct GetAllAdAgentRequestsUseCase<
    'a,
    'b,
    ID: Identifier,
    RE: AdAgentRequestRepository<ID>,
    L: Logger,
> {
    repository: &'a RE,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID: Identifier, RE: AdAgentRequestRepository<ID>, L: Logger>
    GetAllAdAgentRequestsUseCase<'a, 'b, ID, RE, L>
{
    pub fn new(repository: &'a RE, logger: &'b L) -> Self {
        GetAllAdAgentRequestsUseCase {
            repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID: Identifier, RE: AdAgentRequestRepository<ID>, L: Logger>
    AbstractUseCase<(), Vec<AdAgentRequest<ID>>>
    for GetAllAdAgentRequestsUseCase<'a, 'b, ID, RE, L>
{
    async fn execute(&self, request_id: Uuid, _: ()) -> Result<Vec<AdAgentRequest<ID>>, ApiError> {
        self.logger
            .info(request_id, "Get all AdAgentRequests request");
        let result_ad_agent_requests = self.repository.get_all_ad_agent_requests().await;
        match result_ad_agent_requests {
            Ok(result_ad_agent_requests) => {
                self.logger.info(
                    request_id,
                    &format!(
                        "Successfully got all the AdAgentRequests: {:?}",
                        result_ad_agent_requests
                    ),
                );
                Ok(result_ad_agent_requests)
            }
            Err(e) => {
                let err_msg = format!("Failed to get all the AdAgentRequests: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
