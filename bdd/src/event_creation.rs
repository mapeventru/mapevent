use std::sync::Arc;
use std::time::Duration;

use cucumber::{given, then, when, World};
use tokio::sync::RwLock;
use tokio::time::sleep;
use uuid::Uuid;

use application::use_cases::event::create_event_use_case::CreateEventUseCase;
use application::use_cases::event::find_event_use_case::FindEventUseCase;
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::user::find_user_use_case::FindUserUseCase;
use domain::dto::commands::user::UserCreationData;
use domain::entities::identifiers::{EventID, UserID};
use domain::entities::user::UserRole;
use domain::repositories::location_repository::LocationRepository;
use domain::repositories::organizer_repository::OrganizerRepository;
use domain::repositories::user_repository::UserRepository;
use infrastructure::logging::mock_logger::MockLogger;
use infrastructure::repositories::seaorm::seaorm_event_repository::SeaormEventRepository;
use infrastructure::repositories::seaorm::seaorm_location_repository::SeaormLocationRepository;
use infrastructure::repositories::seaorm::seaorm_organizer_repository::SeaormOrganizerRepository;
use infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository;
use server_common::auth::jwt::JWTService;
use server_common::auth::service::AuthService;
use server_common::auth::tg_bot::TelegramOTPService;
use tests::utils::object_mothers::event_mother::EventMother;
use tests::utils::object_mothers::location_mother::LocationMother;
use tests::utils::object_mothers::organizer_mother::OrganizerMother;
use tests::utils::object_mothers::user_mother::UserMother;
use tests::utils::{use_case_mock_setup, TestContext};

#[derive(Debug, World, Default)]
pub struct EventCreationWorld {
    user_password: String,
    tg_account: String,
    request_id: Option<Uuid>,
    tg_server: Option<String>,
    tg_otp_receive: Option<String>,
    logger: Option<MockLogger>,
    context: Option<TestContext>,
    event_repository: Option<SeaormEventRepository>,
    user_repository: Option<SeaormUserRepository>,
    auth_service: Option<AuthService>,
    client: Option<reqwest::Client>,
    user_id: Option<UserID<i32>>,
    authenticated_user_id: Option<UserID<i32>>,
    user_role: Option<UserRole>,
    event_creation_request: Option<domain::dto::requests::event::EventCreationRequest>,
    reference_event: Option<domain::entities::event::Event<i32>>,
    new_event_id: Option<EventID<i32>>,
    found_event: Option<domain::entities::event::Event<i32>>,
    error: Option<String>,
}

#[given("the system is initialized")]
async fn system_initialized(world: &mut EventCreationWorld) {
    dotenv::dotenv().ok();
    let user_password =
        std::env::var("BDD_USER_PASSWORD").expect("BDD_USER_PASSWORD should be set");
    let tg_account = std::env::var("BDD_TG_ACCOUNT").expect("BDD_TG_ACCOUNT should be set");
    let (request_id, logger) = use_case_mock_setup();
    let ctx = TestContext::new("tests").await;
    let event_repo = SeaormEventRepository::new(ctx.conn.clone());
    let user_repo = SeaormUserRepository::new(ctx.conn.clone());

    let tg_bot_token = std::env::var("TG_BOT_TOKEN").unwrap();
    let tg_server = std::env::var("TG_SERVER").unwrap();
    let tg_otp_receive = std::env::var("TG_OTP_RECEIVE").unwrap();
    let telegram_service = TelegramOTPService::new(tg_bot_token, tg_server.clone()).await;
    let auth_service: AuthService = AuthService::new(JWTService::new().unwrap(), telegram_service);
    let client = reqwest::Client::new();

    world.user_password = user_password;
    world.tg_account = tg_account;
    world.request_id = Some(request_id);
    world.tg_server = Some(tg_server);
    world.tg_otp_receive = Some(tg_otp_receive);
    world.auth_service = Some(auth_service);
    world.client = Some(client);
    world.logger = Some(logger);
    world.context = Some(ctx);
    world.event_repository = Some(event_repo);
    world.user_repository = Some(user_repo);
}

#[given("the database contains test data")]
async fn database_contains_test_data(world: &mut EventCreationWorld) {
    let conn = &world.context.as_ref().unwrap().conn;

    let user_repo = SeaormUserRepository::new(conn.clone());
    let mut user_creation_request = UserMother::creation_request(1);
    let user_password = world.user_password.clone();
    let tg_account = world.tg_account.clone();
    user_creation_request.tg_account = tg_account;
    user_creation_request.password = Some(user_password);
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

    world.user_id = Some(id);
}

#[given("I have an event creation request")]
async fn have_event_creation_request(world: &mut EventCreationWorld) {
    let user_id = world.user_id.as_ref().unwrap().clone();
    world.event_creation_request = Some(EventMother::event_creation_request(1));
    world.reference_event = Some(EventMother::event(1, user_id));
}

#[given("I am authenticated as a user")]
async fn authenticated_as_user(world: &mut EventCreationWorld) {
    let user_repo = world.user_repository.as_ref().unwrap().clone();
    let request_id = world.request_id.unwrap();
    let user_password = world.user_password.clone();
    let tg_account = world.tg_account.clone();

    let auth_service = world.auth_service.as_mut().unwrap();

    let otp_request_id = Uuid::new_v4();
    let auth_user_repo = Arc::new(RwLock::new(user_repo.clone()));

    auth_service
        .request_otp(
            &tg_account,
            auth_user_repo,
            request_id,
            Some(otp_request_id.to_string()),
        )
        .await
        .unwrap();

    let mut last_otp: Option<String> = None;
    for i in 0..3 {
        sleep(Duration::from_millis(1000 * i)).await;
        let response = world
            .client
            .as_ref()
            .unwrap()
            .post(format!(
                "{}/GetLastOTP",
                world.tg_otp_receive.as_ref().unwrap()
            ))
            .query(&[("otp_request_id", otp_request_id.clone())])
            .send()
            .await
            .expect("every tg response should be 200 OK");
        if response.status().is_success() {
            last_otp = match response.json().await {
                Ok(Some(last_otp)) => last_otp,
                Ok(None) => continue,
                Err(_) => continue,
            };
            break;
        }
    }

    let response = match last_otp {
        Some(last_otp) => auth_service
            .verify_otp(
                &tg_account[1..],
                last_otp.as_str(),
                Some(otp_request_id.to_string()),
            )
            .await
            .unwrap(),
        None => {
            panic!("no otp retrieved from tg server")
        }
    };

    let response = auth_service
        .verify_password(response.user_id, &user_password)
        .await
        .unwrap();

    let token = response.token.unwrap();
    let (user_id, user_role) = auth_service.verify_token(&token).unwrap();

    world.authenticated_user_id = Some(user_id);
    world.user_role = Some(user_role);
}

#[when("I retrieve my user information")]
async fn retrieve_user_information(world: &mut EventCreationWorld) {
    let user_repo = world.user_repository.as_ref().unwrap();
    let logger = world.logger.as_ref().unwrap();
    let request_id = world.request_id.unwrap();
    let authenticated_user_id = world.authenticated_user_id.as_ref().unwrap().clone();
    let user_role = world.user_role.unwrap();

    let find_user_by_id_use_case = FindUserUseCase::new(user_repo, logger);
    let search_result = find_user_by_id_use_case
        .execute(
            request_id,
            (
                authenticated_user_id.clone(),
                UserRole::System,
                authenticated_user_id,
            ),
        )
        .await;

    match search_result {
        Ok(Some(user)) => {
            assert_eq!(user.get_role(), user_role);
        }
        Ok(None) => {
            world.error = Some("User not found".to_string());
        }
        Err(e) => {
            world.error = Some(format!("Error retrieving user: {:?}", e));
        }
    }
}

#[then("the user role should be correct")]
async fn user_role_correct(world: &mut EventCreationWorld) {
    assert!(world.error.is_none(), "Error occurred: {:?}", world.error);
}

#[when("I create the event")]
async fn create_event(world: &mut EventCreationWorld) {
    if world.error.is_some() {
        return;
    }

    let event_repo = world.event_repository.as_ref().unwrap();
    let logger = world.logger.as_ref().unwrap();
    let user_repo = world.user_repository.as_ref().unwrap();
    let request_id = world.request_id.unwrap();
    let authenticated_user_id = world.authenticated_user_id.as_ref().unwrap().clone();

    let find_user_by_id_use_case = FindUserUseCase::new(user_repo, logger);
    let user = find_user_by_id_use_case
        .execute(
            request_id,
            (
                authenticated_user_id.clone(),
                UserRole::System,
                authenticated_user_id,
            ),
        )
        .await
        .unwrap()
        .unwrap();

    let create_event_use_case = CreateEventUseCase::new(event_repo, logger);
    let result = create_event_use_case
        .execute(
            request_id,
            (
                world.event_creation_request.as_ref().unwrap().clone(),
                user,
                100,
            ),
        )
        .await;

    match result {
        Ok(event_id) => {
            world.new_event_id = Some(event_id);
        }
        Err(e) => {
            world.error = Some(format!("Failed to create event: {:?}", e));
        }
    }
}

#[then("the event should be created successfully")]
async fn event_created_successfully(world: &mut EventCreationWorld) {
    assert!(world.error.is_none(), "Error occurred: {:?}", world.error);
    assert!(world.new_event_id.is_some(), "Event ID should be set");
    assert_eq!(world.new_event_id.clone().unwrap(), 1.into());
}

#[when("I retrieve the created event")]
async fn retrieve_created_event(world: &mut EventCreationWorld) {
    if world.error.is_some() || world.new_event_id.is_none() {
        return;
    }

    let event_repo = world.event_repository.as_ref().unwrap();
    let logger = world.logger.as_ref().unwrap();
    let request_id = world.request_id.unwrap();
    let event_id = world.new_event_id.as_ref().unwrap().clone();

    let find_event_use_case = FindEventUseCase::new(event_repo, logger);
    let result = find_event_use_case.execute(request_id, event_id).await;

    match result {
        Ok(Some(event)) => {
            world.found_event = Some(event);
        }
        Ok(None) => {
            world.error = Some("Event not found after creation".to_string());
        }
        Err(e) => {
            world.error = Some(format!("Error finding event: {:?}", e));
        }
    }
}

#[then("the retrieved event should match the expected event")]
async fn retrieved_event_matches_expected(world: &mut EventCreationWorld) {
    assert!(world.error.is_none(), "Error occurred: {:?}", world.error);
    assert!(world.found_event.is_some(), "Found event should be set");
    assert!(
        world.reference_event.is_some(),
        "Reference event should be set"
    );

    let found_event = world.found_event.as_ref().unwrap();
    let reference_event = world.reference_event.as_ref().unwrap();

    assert!(found_event.eq(reference_event), "Events should match");
}
