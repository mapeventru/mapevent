#[cfg(test)]
mod e2e_tests {
    use crate::utils::object_mothers::event_mother::EventMother;
    use crate::utils::object_mothers::location_mother::LocationMother;
    use crate::utils::object_mothers::organizer_mother::OrganizerMother;
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::{use_case_mock_setup, TestContext};
    use application::use_cases::event::create_event_use_case::CreateEventUseCase;
    use application::use_cases::event::find_event_use_case::FindEventUseCase;
    use application::use_cases::interfaces::AbstractUseCase;
    use application::use_cases::user::find_user_by_tg_account_use_case::FindUserByTgAccountUseCase;
    use axum_server::tg_bot::TelegramOTPService;
    use domain::entities::tg_account::TgAccount;
    use domain::entities::user::UserRole;
    use domain::repositories::location_repository::LocationRepository;
    use domain::repositories::organizer_repository::OrganizerRepository;
    use domain::repositories::user_repository::UserRepository;
    use infrastructure::logging::mock_logger::MockLogger;
    use infrastructure::repositories::seaorm::seaorm_event_repository::SeaormEventRepository;
    use infrastructure::repositories::seaorm::seaorm_location_repository::SeaormLocationRepository;
    use infrastructure::repositories::seaorm::seaorm_organizer_repository::SeaormOrganizerRepository;
    use infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository;
    use sea_orm::DatabaseConnection;

    use uuid::Uuid;

    pub async fn common_params() -> (Uuid, MockLogger, SeaormEventRepository, TestContext) {
        let (request_id, logger) = use_case_mock_setup();
        let ctx = TestContext::new().await;
        let repo = SeaormEventRepository::new(ctx.conn.clone());
        (request_id, logger, repo, ctx)
    }

    pub async fn fill_db(conn: &DatabaseConnection) {
        let user_repo = SeaormUserRepository::new(conn.clone());
        let user_creation_data = UserMother::creation_data(1);
        user_repo.create(user_creation_data).await.unwrap();
        let mut user = user_repo.find_by_id(1.into()).await.unwrap().unwrap();
        user.set_role(UserRole::AdAgent);
        println!("user_tg: {:#?}", user.get_tg_account());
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

    #[tokio::test]
    async fn test_event_create() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let event_creation_request = EventMother::event_creation_request(1);
        let reference_event = EventMother::event(1);
        let reference_user = UserMother::entity(1);
        let user_repo = SeaormUserRepository::new(ctx.conn.clone());
        let tg_account = TgAccount::new("@tg_username").unwrap();
        let tg_bot_token = std::env::var("TG_BOT_TOKEN").unwrap();
        let tg_server = std::env::var("TG_SERVER").unwrap();
        let telegram_service = TelegramOTPService::new(tg_bot_token, tg_server).await;
        let telegram_service_for_bot = telegram_service.clone();
        tokio::spawn(async move {
            telegram_service_for_bot.start_bot_listener().await;
        });

        let user_find_use_case = FindUserByTgAccountUseCase::new(&user_repo, &logger);
        let user = user_find_use_case
            .execute(request_id, tg_account)
            .await
            .expect("Should succeed")
            .expect("Should succeed");

        assert!(user.eq(&reference_user));

        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let new_event_id = create_event_use_case
            .execute(request_id, (event_creation_request, user, 100))
            .await
            .expect("Should succeed");

        assert_eq!(new_event_id, 1.into());

        let find_event_use_case = FindEventUseCase::new(&event_repo, &logger);
        let found_event = find_event_use_case
            .execute(request_id, new_event_id)
            .await
            .expect("Should succeed")
            .expect("Should succeed");

        assert!(found_event.eq(&reference_event));
    }
}
