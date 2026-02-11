#[cfg(test)]
mod integration_tests {
    use crate::utils::object_mothers::location_mother::LocationMother;
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::{use_case_mock_setup, TestContext};
    use application::use_cases::interfaces::AbstractUseCase;
    use application::use_cases::location::create_location_use_case::CreateLocationUseCase;
    use application::use_cases::location::find_location_use_case::FindLocationUseCase;
    use domain::entities::identifiers::LocationID;
    use domain::entities::user::{User, UserRole};
    use domain::repositories::location_repository::LocationRepository;
    use infrastructure::logging::mock_logger::MockLogger;
    use infrastructure::repositories::seaorm::seaorm_location_repository::SeaormLocationRepository;

    use sea_orm::DatabaseConnection;
    use uuid::Uuid;

    pub async fn common_params() -> (Uuid, MockLogger, SeaormLocationRepository, TestContext) {
        let (request_id, logger) = use_case_mock_setup();
        let ctx = TestContext::new(".").await;
        let repo = SeaormLocationRepository::new(ctx.conn.clone());
        (request_id, logger, repo, ctx)
    }

    pub async fn fill_db(conn: &DatabaseConnection) {
        let location_repo = SeaormLocationRepository::new(conn.clone());
        let location_creation_data = LocationMother::creation_data(1);
        location_repo.create(location_creation_data).await.unwrap();
    }

    #[tokio::test]
    async fn test_location_create_success() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let creation_request = LocationMother::creation_request(1 as usize);
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let new_location_id = create_event_use_case
            .execute(
                request_id,
                (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
            )
            .await
            .expect("Should succeed");

        assert_eq!(new_location_id, 1.into());
    }

    #[tokio::test]
    async fn test_location_create_empty_address() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let mut creation_request = LocationMother::creation_request(0 as usize);
        creation_request.address = "".to_owned();
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let result = create_event_use_case
            .execute(
                request_id,
                (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_location_create_latitude_underflow() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let mut creation_request = LocationMother::creation_request(0 as usize);
        creation_request.latitude = "-91".to_owned();
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let result = create_event_use_case
            .execute(
                request_id,
                (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_location_create_latitude_overflow() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let mut creation_request = LocationMother::creation_request(0 as usize);
        creation_request.latitude = "91".to_owned();
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let result = create_event_use_case
            .execute(
                request_id,
                (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_location_create_longitude_underflow() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let mut creation_request = LocationMother::creation_request(0 as usize);
        creation_request.longitude = "-181".to_owned();
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let result = create_event_use_case
            .execute(
                request_id,
                (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_location_create_longitude_overflow() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let mut creation_request = LocationMother::creation_request(0 as usize);
        creation_request.longitude = "181".to_owned();
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let result = create_event_use_case
            .execute(
                request_id,
                (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_location_find_success() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let expected_location = LocationMother::location(1);
        let find_location_use_case = FindLocationUseCase::new(&repo, &logger);

        let new_location = find_location_use_case
            .execute(request_id, 1.into())
            .await
            .expect("Should succeed")
            .expect("Should succeed");

        assert!(new_location.eq(&expected_location));
    }

    #[tokio::test]
    async fn test_location_not_found() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let use_case = FindLocationUseCase::new(&repo, &logger);

        let found = use_case
            .execute(request_id, LocationID::new(2))
            .await
            .expect("Should succeed");

        assert_eq!(found.is_none(), true);
    }

    #[tokio::test]
    async fn test_location_find_empty_repo() {
        let (request_id, logger, repo, _ctx) = common_params().await;
        let use_case = FindLocationUseCase::new(&repo, &logger);

        let found = use_case
            .execute(request_id, LocationID::new(1))
            .await
            .expect("Should succeed");

        assert_eq!(found.is_none(), true);
    }
}
