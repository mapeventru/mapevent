#[cfg(test)]
mod unit_tests {
    use crate::utils::object_mothers::ad_agent_mother::AdAgentRequestMother;
    use crate::utils::use_case_mock_setup;
    use application::use_cases::ad_agent_request::create_ad_agent_request_use_case::CreateAdAgentRequestUseCase;
    use application::use_cases::interfaces::AbstractUseCase;
    use domain::entities::identifiers::{AdAgentRequestID, Identifier};
    use domain::repositories::ad_agent_request_repository::MockAdAgentRequestRepository;
    use infrastructure::logging::mock_logger::MockLogger;

    use futures::executor::block_on;
    use uuid::Uuid;

    pub fn common_params<ID: Identifier>() -> (Uuid, MockLogger, MockAdAgentRequestRepository<ID>) {
        let (request_id, logger) = use_case_mock_setup();
        let ad_agent_request_repo = MockAdAgentRequestRepository::new();
        (request_id, logger, ad_agent_request_repo)
    }

    #[test]
    pub fn test_create_ad_agent_request_success() {
        let (request_id, logger, mut ad_agent_request_repo) = common_params();
        ad_agent_request_repo
            .expect_create()
            .once()
            .return_once(|_e| Ok(AdAgentRequestID::new(1)));
        let ad_agent_request_creation_request = AdAgentRequestMother::creation_request(1);
        let create_ad_agent_request_use_case =
            CreateAdAgentRequestUseCase::new(&ad_agent_request_repo, &logger);

        let new_event_id = block_on(
            create_ad_agent_request_use_case.execute(request_id, ad_agent_request_creation_request),
        )
        .expect("Should succeed");

        assert_eq!(new_event_id, 1.into());
    }

    #[test]
    pub fn test_create_ad_agent_request_incorrect_user_id() {
        let (request_id, logger, mut ad_agent_request_repo) = common_params();
        ad_agent_request_repo
            .expect_create()
            .never()
            .return_once(|_e| Ok(AdAgentRequestID::new(1)));
        let mut ad_agent_request_creation_request = AdAgentRequestMother::creation_request(1);
        ad_agent_request_creation_request.user_id = "incorrect_id".to_owned();
        let create_ad_agent_request_use_case =
            CreateAdAgentRequestUseCase::new(&ad_agent_request_repo, &logger);

        let result = block_on(
            create_ad_agent_request_use_case.execute(request_id, ad_agent_request_creation_request),
        );

        assert!(result.is_err());
    }
}
