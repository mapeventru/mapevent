#[cfg(test)]
mod integration_tests {
    use crate::utils::object_mothers::ad_agent_mother::AdAgentRequestMother;
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::use_case_mock_setup;
    use crate::utils::TestContext;
    use application::use_cases::ad_agent_request::create_ad_agent_request_use_case::CreateAdAgentRequestUseCase;
    use application::use_cases::interfaces::AbstractUseCase;
    use domain::repositories::user_repository::UserRepository;
    use infrastructure::{
        logging::mock_logger::MockLogger,
        repositories::seaorm::seaorm_ad_agent_request_repository::SeaormAdAgentRequestRepository,
        repositories::seaorm::seaorm_user_repository::SeaormUserRepository,
    };

    use sea_orm::DatabaseConnection;
    use uuid::Uuid;

    pub async fn common_params() -> (
        Uuid,
        MockLogger,
        SeaormAdAgentRequestRepository,
        TestContext,
    ) {
        let (request_id, logger) = use_case_mock_setup();
        let ctx = TestContext::new(".").await;
        let repo = SeaormAdAgentRequestRepository::new(ctx.conn.clone());
        (request_id, logger, repo, ctx)
    }

    pub async fn fill_db(conn: &DatabaseConnection) {
        let user_repo = SeaormUserRepository::new(conn.clone());
        let user_creation_data = UserMother::creation_data(1);
        user_repo.create(user_creation_data).await.unwrap();
        let user_creation_data = UserMother::creation_data(2);
        user_repo.create(user_creation_data).await.unwrap();
    }

    #[tokio::test]
    pub async fn test_create_ad_agent_request_success() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let ad_agent_request_creation_request = AdAgentRequestMother::creation_request(1);
        let create_ad_agent_request_use_case = CreateAdAgentRequestUseCase::new(&repo, &logger);

        let new_event_id = create_ad_agent_request_use_case
            .execute(request_id, ad_agent_request_creation_request)
            .await
            .expect("Should succeed");

        assert_eq!(new_event_id, 1.into());
    }

    #[tokio::test]
    pub async fn test_create_ad_agent_request_incorrect_user_id() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let mut ad_agent_request_creation_request = AdAgentRequestMother::creation_request(2);
        ad_agent_request_creation_request.user_id = "incorrect_id".to_owned();
        let create_ad_agent_request_use_case = CreateAdAgentRequestUseCase::new(&repo, &logger);

        let result = create_ad_agent_request_use_case
            .execute(request_id, ad_agent_request_creation_request)
            .await;

        assert!(result.is_err());
    }
}
