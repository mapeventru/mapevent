#[cfg(test)]
mod integration_tests {
    use crate::utils::object_mothers::organizer_mother::OrganizerMother;
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::{use_case_mock_setup, TestContext};
    use application::use_cases::interfaces::AbstractUseCase;
    use application::use_cases::organizer::create_organizer_use_case::CreateOrganizerUseCase;
    use application::use_cases::organizer::find_organizer_use_case::FindOrganizerUseCase;
    use domain::entities::identifiers::OrganizerID;
    use domain::entities::user::{User, UserRole};
    use domain::repositories::organizer_repository::OrganizerRepository;
    use infrastructure::logging::mock_logger::MockLogger;
    use infrastructure::repositories::seaorm::seaorm_organizer_repository::SeaormOrganizerRepository;

    use sea_orm::DatabaseConnection;
    use uuid::Uuid;

    pub async fn common_params() -> (Uuid, MockLogger, SeaormOrganizerRepository, TestContext) {
        let (request_id, logger) = use_case_mock_setup();
        let ctx = TestContext::new(".").await;
        let repo = SeaormOrganizerRepository::new(ctx.conn.clone());
        (request_id, logger, repo, ctx)
    }

    pub async fn fill_db(conn: &DatabaseConnection) {
        let organizer_repo = SeaormOrganizerRepository::new(conn.clone());
        let organizer_creation_data = OrganizerMother::creation_data(1);
        organizer_repo
            .create(organizer_creation_data)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn test_organizer_create_success() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let organizer_id = OrganizerID::new(1);
        let organizer_creation_request =
            OrganizerMother::<i32>::creation_request(*organizer_id.inner());
        let create_organizer_use_case = CreateOrganizerUseCase::new(&repo, &logger);

        let new_organizer_id = create_organizer_use_case
            .execute(
                request_id,
                (
                    organizer_creation_request.clone(),
                    user,
                    User::<i32>::DEFAULT_RATING,
                ),
            )
            .await
            .expect("Should succeed");

        assert_eq!(new_organizer_id, organizer_id);
    }

    #[tokio::test]
    async fn test_organizer_create_empty_name() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let organizer_id = OrganizerID::new(1);
        let mut organizer_creation_request =
            OrganizerMother::<i32>::creation_request(*organizer_id.inner());
        organizer_creation_request.name = "".to_owned();
        let create_organizer_use_case = CreateOrganizerUseCase::new(&repo, &logger);

        let result = create_organizer_use_case
            .execute(
                request_id,
                (
                    organizer_creation_request.clone(),
                    user,
                    User::<i32>::DEFAULT_RATING,
                ),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_organizer_create_name_too_short() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let organizer_id = OrganizerID::new(1);
        let mut organizer_creation_request =
            OrganizerMother::<i32>::creation_request(*organizer_id.inner());
        organizer_creation_request.name = "Bo".to_owned();
        let create_organizer_use_case = CreateOrganizerUseCase::new(&repo, &logger);

        let result = create_organizer_use_case
            .execute(
                request_id,
                (
                    organizer_creation_request.clone(),
                    user,
                    User::<i32>::DEFAULT_RATING,
                ),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_organizer_create_name_too_long() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let organizer_id = OrganizerID::new(1);
        let mut organizer_creation_request =
            OrganizerMother::<i32>::creation_request(*organizer_id.inner());
        organizer_creation_request.name = "thischaractersusernamethatpassnot".to_owned();
        let create_organizer_use_case = CreateOrganizerUseCase::new(&repo, &logger);

        let result = create_organizer_use_case
            .execute(
                request_id,
                (
                    organizer_creation_request.clone(),
                    user,
                    User::<i32>::DEFAULT_RATING,
                ),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_organizer_create_name_with_extra_symbols() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let organizer_id = OrganizerID::new(1);
        let mut organizer_creation_request =
            OrganizerMother::<i32>::creation_request(*organizer_id.inner());
        organizer_creation_request.name = "Abc123#!?".to_owned();
        let create_organizer_use_case = CreateOrganizerUseCase::new(&repo, &logger);

        let result = create_organizer_use_case
            .execute(
                request_id,
                (
                    organizer_creation_request.clone(),
                    user,
                    User::<i32>::DEFAULT_RATING,
                ),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_organizer_find_success() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let find_organizer_use_case = FindOrganizerUseCase::new(&repo, &logger);
        let organizer_id = OrganizerID::new(1);
        let expected_organizer = OrganizerMother::<i32>::entity(*organizer_id.inner());

        let new_organizer = find_organizer_use_case
            .execute(request_id, organizer_id)
            .await
            .expect("Should succeed")
            .expect("Should succeed");

        assert!(new_organizer.eq(&expected_organizer));
    }

    #[tokio::test]
    async fn test_organizer_not_found() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let find_organizer_use_case = FindOrganizerUseCase::new(&repo, &logger);
        let organizer_id = OrganizerID::new(2);

        let found = find_organizer_use_case
            .execute(request_id, organizer_id)
            .await
            .expect("Should succeed");

        assert_eq!(found.is_none(), true);
    }
}
