#[cfg(test)]
mod integration_tests {
    use crate::utils::use_case_mock_setup;
    use crate::utils::{object_mothers::user_mother::UserMother, TestContext};
    use application::use_cases::interfaces::AbstractUseCase;
    use application::use_cases::user::create_user_use_case::CreateUserUseCase;
    use application::use_cases::user::find_user_use_case::FindUserUseCase;
    use application::use_cases::user::remove_user_use_case::RemoveUserUseCase;
    use domain::entities::identifiers::UserID;
    use domain::entities::user::UserRole;
    use domain::repositories::user_repository::UserRepository;
    use infrastructure::{
        logging::mock_logger::MockLogger,
        repositories::seaorm::seaorm_user_repository::SeaormUserRepository,
    };

    use sea_orm::DatabaseConnection;
    use uuid::Uuid;

    pub async fn common_params() -> (Uuid, MockLogger, SeaormUserRepository, TestContext) {
        let (request_id, logger) = use_case_mock_setup();
        let _ctx = TestContext::new(".").await;
        let repo = SeaormUserRepository::new(_ctx.conn.clone());
        (request_id, logger, repo, _ctx)
    }

    pub async fn fill_db_with_user(conn: &DatabaseConnection) {
        let user_repo = SeaormUserRepository::new(conn.clone());
        let user_creation_data = UserMother::creation_data(1);
        user_repo.create(user_creation_data).await.unwrap();
    }

    #[tokio::test]
    async fn test_user_create_success() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let user_creation_request = UserMother::creation_request(*user_id.inner());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let new_user_id = create_user_use_case
            .execute(request_id, user_creation_request)
            .await
            .expect("Should succeed");

        assert_eq!(new_user_id, user_id);
    }

    #[tokio::test]
    async fn test_user_create_empty_first_name() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.first_name = Some("".to_owned());
        let create_user_use_case: CreateUserUseCase<'_, '_, i32, SeaormUserRepository, MockLogger> =
            CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_create_empty_last_name() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.last_name = Some("".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_create_first_name_too_short() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.first_name = Some("Bo".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_create_last_name_too_short() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.last_name = Some("Bo".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_create_first_name_too_long() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.first_name = Some("thischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpass".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_create_last_name_too_long() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.last_name = Some("thischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpass".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_create_empty_email() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.email = Some("".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_create_incorrect_email() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.email = Some("incorrect_email".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_create_incorrect_phone() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.phone = Some("incorrect_phone".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_create_incorrect_tg_account() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.tg_account = "incorrect_tg_account".to_owned();
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_create_first_name_with_numbers() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.first_name = Some("John123".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_create_last_name_with_numbers() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.last_name = Some("Smith123".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = create_user_use_case
            .execute(request_id, user_creation_request)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_user_find_success() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db_with_user(&ctx.conn).await;
        let find_user_use_case = FindUserUseCase::new(&repo, &logger);
        let user = UserMother::entity(1);
        let expected_user = user.clone();

        let new_user = find_user_use_case
            .execute(
                request_id,
                (
                    user.get_id().to_owned(),
                    user.get_role(),
                    user.get_id().to_owned(),
                ),
            )
            .await
            .expect("Should succeed")
            .expect("Should succeed");

        assert!(new_user.eq(&expected_user));
    }

    #[tokio::test]
    async fn test_user_not_found() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let find_user_use_case = FindUserUseCase::new(&repo, &logger);
        let user = UserMother::entity(1);

        let found = find_user_use_case
            .execute(
                request_id,
                (
                    user.get_id().to_owned(),
                    user.get_role(),
                    user.get_id().to_owned(),
                ),
            )
            .await
            .expect("Should succeed");

        assert_eq!(found.is_none(), true);
    }

    #[tokio::test]
    async fn test_user_delete() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let user_id = UserID::new(1);
        let remove_use_case = RemoveUserUseCase::new(&repo, &logger);

        let removed_id = remove_use_case
            .execute(
                request_id,
                (user_id.clone(), UserRole::Default, user_id.clone()),
            )
            .await
            .expect("Should succeed");

        assert_eq!(removed_id, user_id);
    }
}
