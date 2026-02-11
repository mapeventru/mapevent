#[cfg(test)]
mod e2e_tests {
    use std::sync::Arc;
    use std::time::Duration;

    use crate::utils::object_mothers::event_mother::EventMother;
    use crate::utils::object_mothers::location_mother::LocationMother;
    use crate::utils::object_mothers::organizer_mother::OrganizerMother;
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::{use_case_mock_setup, TestContext};
    use application::use_cases::event::create_event_use_case::CreateEventUseCase;
    use application::use_cases::event::find_event_use_case::FindEventUseCase;
    use application::use_cases::interfaces::AbstractUseCase;
    use application::use_cases::user::find_user_use_case::FindUserUseCase;
    use domain::dto::commands::user::UserCreationData;
    use domain::entities::identifiers::UserID;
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
    use server_common::auth::jwt::JWTService;
    use server_common::auth::service::AuthService;
    use server_common::auth::tg_bot::TelegramOTPService;
    use tokio::sync::RwLock;
    use tokio::time::sleep;
    use uuid::Uuid;

    const USER_PASSWORD: &'static str = "abcdef123#";
    const TG_ACCOUNT: &'static str = "@map_event_test_user";

    pub async fn common_params() -> (Uuid, MockLogger, SeaormEventRepository, TestContext) {
        let (request_id, logger) = use_case_mock_setup();
        let ctx = TestContext::new(".").await;
        let repo = SeaormEventRepository::new(ctx.conn.clone());
        (request_id, logger, repo, ctx)
    }

    pub async fn fill_db(conn: &DatabaseConnection) -> UserID<i32> {
        let user_repo = SeaormUserRepository::new(conn.clone());
        let mut user_creation_request = UserMother::creation_request(1);
        user_creation_request.tg_account = TG_ACCOUNT.to_string();
        user_creation_request.password = Some(USER_PASSWORD.to_string());
        let user_creation_data = UserCreationData::from_request(user_creation_request).unwrap();
        let id = user_repo.create(user_creation_data).await.unwrap();
        let mut user = user_repo.find_by_id(id.clone()).await.unwrap().unwrap();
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
        return id;
    }

    async fn authenticate(
        user_repo: SeaormUserRepository,
        request_id: Uuid,
    ) -> (UserID<i32>, UserRole) {
        let tg_bot_token = std::env::var("TG_BOT_TOKEN").unwrap();
        let tg_server = std::env::var("TG_SERVER").unwrap();
        let telegram_service = TelegramOTPService::new(tg_bot_token, tg_server.clone()).await;
        let auth_service: AuthService =
            AuthService::new(JWTService::new().unwrap(), telegram_service);
        let client = reqwest::Client::new();
        let otp_request_id = Uuid::new_v4();
        let auth_user_repo = Arc::new(RwLock::new(user_repo));
        auth_service
            .request_otp(
                TG_ACCOUNT,
                auth_user_repo,
                request_id,
                Some(otp_request_id.to_string()),
            )
            .await
            .unwrap();

        let mut last_otp: Option<String> = None;
        for _ in 0..3 {
            sleep(Duration::from_millis(500)).await;
            let response = client
                .post(format!("{}/GetLastOTP", tg_server))
                .query(&[("otp_request_id", otp_request_id.clone())])
                .send()
                .await
                .unwrap();
            if response.status().is_success() {
                last_otp = match response.json().await {
                    Ok(last_otp) => last_otp,
                    Err(_) => continue,
                };
                println!("Success: {:?}", last_otp);
                break;
            } else {
                println!("Request failed with status: {}", response.status());
            }
        }
        let response = match last_otp {
            Some(last_otp) => auth_service
                .verify_otp(
                    &TG_ACCOUNT[1..],
                    last_otp.as_str(),
                    Some(otp_request_id.to_string()),
                )
                .await
                .unwrap(),
            None => {
                panic!("no otp retrieved from tg server")
            }
        };

        assert!(!response.authentication_complete);
        assert!(response.password_required);
        assert!(response.token.is_none());

        let response = auth_service
            .verify_password(response.user_id, USER_PASSWORD)
            .await
            .unwrap();

        assert!(response.authentication_complete);
        assert!(!response.password_required);

        let token = response.token.unwrap();
        auth_service.verify_token(&token).unwrap()
    }

    #[tokio::test]
    async fn test_event_create() {
        let (request_id, logger, event_repo, ctx) = common_params().await;
        let user_id = fill_db(&ctx.conn).await;
        let event_creation_request = EventMother::event_creation_request(1);
        let reference_event = EventMother::event(1, user_id.clone());

        let user_repo = SeaormUserRepository::new(ctx.conn.clone());
        let (user_id, user_role) = authenticate(user_repo.clone(), request_id).await;

        let find_user_by_id_use_case = FindUserUseCase::new(&user_repo, &logger);
        let search_result = find_user_by_id_use_case
            .execute(request_id, (user_id.clone(), UserRole::System, user_id))
            .await;
        let user = search_result.unwrap().unwrap();
        assert_eq!(user.get_role(), user_role);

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
