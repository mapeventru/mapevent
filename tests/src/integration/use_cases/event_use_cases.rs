#[cfg(test)]
mod integration_tests {
    use crate::utils::object_mothers::event_mother::EventMother;
    use crate::utils::object_mothers::location_mother::LocationMother;
    use crate::utils::object_mothers::organizer_mother::OrganizerMother;
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::{use_case_mock_setup, TestContext};
    use application::use_cases::event::create_event_use_case::CreateEventUseCase;
    use application::use_cases::event::find_event_use_case::FindEventUseCase;
    use application::use_cases::event::remove_event_use_case::RemoveEventUseCase;
    use application::use_cases::event::search_events_use_case::SearchEventsUseCase;
    use application::use_cases::interfaces::AbstractUseCase;
    use domain::entities::coordinates::{Coordinates, Latitude, Longitude};
    use domain::entities::event::{CategoryFilter, CoordinateFilter, EventFilter, EventStatus};
    use domain::entities::identifiers::{CategoryID, UserID};
    use domain::entities::pagination::PaginationRequest;
    use domain::entities::user::UserRole;
    use domain::repositories::event_repository::EventRepository;
    use domain::repositories::location_repository::LocationRepository;
    use domain::repositories::organizer_repository::OrganizerRepository;
    use domain::repositories::user_repository::UserRepository;
    use infrastructure::logging::mock_logger::MockLogger;
    use infrastructure::repositories::seaorm::seaorm_event_repository::SeaormEventRepository;

    use infrastructure::repositories::seaorm::seaorm_location_repository::SeaormLocationRepository;
    use infrastructure::repositories::seaorm::seaorm_organizer_repository::SeaormOrganizerRepository;
    use infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository;
    use sea_orm::DatabaseConnection;
    use std::collections::HashSet;
    use uuid::Uuid;

    pub async fn common_params() -> (Uuid, MockLogger, SeaormEventRepository, TestContext) {
        let (request_id, logger) = use_case_mock_setup();
        let ctx = TestContext::new(".").await;
        let repo = SeaormEventRepository::new(ctx.conn.clone());
        (request_id, logger, repo, ctx)
    }

    pub async fn fill_db(conn: &DatabaseConnection) {
        let user_repo = SeaormUserRepository::new(conn.clone());
        let user_creation_data = UserMother::creation_data(1);
        user_repo.create(user_creation_data).await.unwrap();
        let mut user = user_repo.find_by_id(1.into()).await.unwrap().unwrap();
        user.set_role(UserRole::AdAgent);
        _ = user_repo.update(&user);
        let location_repo = SeaormLocationRepository::new(conn.clone());
        let location_creation_data = LocationMother::creation_data(1);
        location_repo.create(location_creation_data).await.unwrap();
        let organizer_repo = SeaormOrganizerRepository::new(conn.clone());
        let organizer_creation_data = OrganizerMother::creation_data(1);
        organizer_repo
            .create(organizer_creation_data)
            .await
            .unwrap();
    }

    pub async fn fill_db_with_event(conn: &DatabaseConnection) {
        fill_db(conn).await;
        let event_repo = SeaormEventRepository::new(conn.clone());
        let event_creation_data = EventMother::event_creation_data(1);
        let user_id = UserID::new(1);
        event_repo
            .create(event_creation_data, user_id)
            .await
            .unwrap();
        event_repo.publish_event(1.into()).await.unwrap();
    }

    #[tokio::test]
    async fn test_event_create_success() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let event_creation_request = EventMother::event_creation_request(1);
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let new_event_id = create_event_use_case
            .execute(request_id, (event_creation_request, ad_agent, 100))
            .await
            .expect("Should succeed");

        assert_eq!(new_event_id, 1.into());
    }

    #[tokio::test]
    async fn test_event_create_empty_title() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let mut event_creation_request = EventMother::event_creation_request(1);
        event_creation_request.title = "".to_owned();
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = create_event_use_case
            .execute(request_id, (event_creation_request, ad_agent, 100))
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_event_create_empty_description() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let mut event_creation_request = EventMother::event_creation_request(1);
        event_creation_request.description = "".to_owned();
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = create_event_use_case
            .execute(request_id, (event_creation_request, ad_agent, 100))
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_event_create_latitude_underflow() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let mut event_creation_request = EventMother::event_creation_request(1);
        event_creation_request.latitude = -91.0;
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = create_event_use_case
            .execute(request_id, (event_creation_request, ad_agent, 100))
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_event_create_latitude_overflow() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let mut event_creation_request = EventMother::event_creation_request(1);
        event_creation_request.latitude = 91.0;
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = create_event_use_case
            .execute(request_id, (event_creation_request, ad_agent, 100))
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_event_create_longitude_underflow() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let mut event_creation_request = EventMother::event_creation_request(1);
        event_creation_request.longitude = -181.0;
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = create_event_use_case
            .execute(request_id, (event_creation_request, ad_agent, 100))
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_event_create_longitude_overflow() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let mut event_creation_request = EventMother::event_creation_request(1);
        event_creation_request.longitude = 181.0;
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = create_event_use_case
            .execute(request_id, (event_creation_request, ad_agent, 100))
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_event_create_end_time_before_start_time() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let mut event_creation_request = EventMother::event_creation_request(1);
        (
            event_creation_request.start_datetime,
            event_creation_request.end_datetime,
        ) = (
            event_creation_request.end_datetime,
            event_creation_request.start_datetime,
        );
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = create_event_use_case
            .execute(request_id, (event_creation_request, ad_agent, 100))
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_event_find_success() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db_with_event(&ctx.conn).await;
        let user_id = UserID::new(1);
        let mut expected_event = EventMother::event(1, user_id);
        expected_event.set_status(EventStatus::Published);
        let find_event_use_case = FindEventUseCase::new(&event_repo, &logger);

        let new_event = find_event_use_case
            .execute(request_id, 1.into())
            .await
            .expect("Should succeed")
            .expect("Should succeed");

        println!("new_event: {:#?}", new_event);
        println!("expected_event: {:#?}", expected_event);
        assert!(new_event.eq(&expected_event));
    }

    #[tokio::test]
    async fn test_event_search_success() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db_with_event(&ctx.conn).await;
        let user_id = UserID::new(1);
        let expected_event = EventMother::event(1, user_id);
        let category_ids: HashSet<CategoryID<_>> = [CategoryID::new(2), CategoryID::new(1)].into();
        let coordinate_filter = CoordinateFilter {
            target_coordinates: Coordinates::new(
                Latitude::new(44.999).unwrap(),
                Longitude::new(60.001).unwrap(),
            ),
            distance_km: Some(1.0),
        };
        let filter = EventFilter {
            datetime_filter: None,
            category_filter: Some(CategoryFilter { category_ids }),
            coordinate_filter,
            location_filter: None,
            pagination: PaginationRequest {
                page_size: 10,
                current_page: 0,
            },
        };
        let search_event_use_case = SearchEventsUseCase::new(&event_repo, &logger);

        let search_results = search_event_use_case
            .execute(request_id, (filter, 50.0, 100))
            .await
            .expect("Should succeed");

        let res = FindEventUseCase::new(&event_repo, &logger)
            .execute(request_id, 1.into())
            .await
            .unwrap();
        println!("res: {:#?}", res);

        assert_eq!(search_results.events.len(), 1);
        let found_event = search_results.events.first().unwrap();
        assert!(found_event.eq(&expected_event));
    }

    #[tokio::test]
    async fn test_event_delete() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db_with_event(&ctx.conn).await;
        let remove_use_case = RemoveEventUseCase::new(&event_repo, &logger);

        let removed_id = remove_use_case
            .execute(request_id, (UserRole::Moderator, 1.into()))
            .await
            .expect("Should succeed");

        assert_eq!(removed_id, 1.into());
    }

    #[tokio::test]
    async fn test_event_delete_not_found() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let remove_use_case = RemoveEventUseCase::new(&event_repo, &logger);

        let removed_id = remove_use_case
            .execute(request_id, (UserRole::Moderator, 1.into()))
            .await
            .expect("Should succeed");

        assert_eq!(removed_id, 1.into());
    }

    #[tokio::test]
    async fn test_event_search_not_found() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db_with_event(&ctx.conn).await;
        let category_ids: HashSet<CategoryID<_>> = [CategoryID::new(789)].into();
        let coordinate_filter = CoordinateFilter {
            target_coordinates: Coordinates::new(
                Latitude::new(45.0).unwrap(),
                Longitude::new(66.0).unwrap(),
            ),
            distance_km: Some(0.01),
        };
        let filter = EventFilter {
            datetime_filter: None,
            category_filter: Some(CategoryFilter { category_ids }),
            coordinate_filter,
            location_filter: None,
            pagination: PaginationRequest {
                page_size: 10,
                current_page: 0,
            },
        };
        let search_event_use_case = SearchEventsUseCase::new(&event_repo, &logger);

        let search_results = search_event_use_case
            .execute(request_id, (filter, 50.0, 100))
            .await
            .expect("Should succeed");

        assert_eq!(search_results.events.is_empty(), true);
    }
}
