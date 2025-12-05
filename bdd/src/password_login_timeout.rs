use std::sync::Arc;
use std::time::Duration;

use chrono::TimeDelta;
use cucumber::{given, then, when, World};
use domain::errors::{ApiError, StatusCode};
use tokio::sync::RwLock;
use tokio::time::{sleep, sleep_until, Instant};
use uuid::Uuid;

use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::user::find_user_use_case::FindUserUseCase;
use domain::dto::commands::user::UserCreationData;
use domain::entities::identifiers::UserID;
use domain::entities::user::{User, UserRole};
use domain::repositories::user_repository::UserRepository;
use infrastructure::logging::mock_logger::MockLogger;
use infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository;
use server_common::auth::jwt::JWTService;
use server_common::auth::service::{AuthResponse, AuthService};
use server_common::auth::tg_bot::TelegramOTPService;
use tests::utils::object_mothers::user_mother::UserMother;
use tests::utils::{use_case_mock_setup, TestContext};

#[derive(World, Default, Debug)]
pub struct PasswordLoginTimeoutWorld {
    user_password: String,
    tg_account: String,
    request_id: Option<Uuid>,
    logger: Option<MockLogger>,
    context: Option<TestContext>,
    user_repository: Option<SeaormUserRepository>,
    auth_service: Option<AuthService>,
    client: Option<reqwest::Client>,
    tg_server: Option<String>,
    tg_otp_receive: Option<String>,
    user_id: Option<UserID<i32>>,
    user: Option<User<i32>>,
    authenticated_user_id: Option<UserID<i32>>,
    user_role: Option<UserRole>,
    is_password_outdated: bool,
    password_response: Option<Result<AuthResponse, ApiError>>,
    search_result: Option<Result<Option<User<i32>>, ApiError>>,
    password_login_timeout: Duration,
    got_timeout_timestamp: Option<Instant>,
}

#[given("the system is initialized")]
async fn system_initialized(world: &mut PasswordLoginTimeoutWorld) {
    dotenv::dotenv().ok();
    let user_password =
        std::env::var("BDD_USER_PASSWORD").expect("BDD_USER_PASSWORD should be set");
    let tg_account = std::env::var("BDD_TG_ACCOUNT").expect("BDD_TG_ACCOUNT should be set");

    let (request_id, logger) = use_case_mock_setup();
    let ctx = TestContext::new("tests").await;
    let user_repo = SeaormUserRepository::new(ctx.conn.clone());

    let tg_bot_token = std::env::var("TG_BOT_TOKEN").unwrap();
    let tg_server = std::env::var("TG_SERVER").unwrap();
    let tg_otp_receive = std::env::var("TG_OTP_RECEIVE").unwrap();
    let telegram_service = TelegramOTPService::new(tg_bot_token, tg_server.clone()).await;
    let mut auth_service: AuthService =
        AuthService::new(JWTService::new().unwrap(), telegram_service);
    let client = reqwest::Client::new();
    let password_login_timeout = Duration::from_secs(6);
    auth_service.set_password_login_ban_timeout(
        TimeDelta::from_std(password_login_timeout).expect("should convert"),
    );

    world.user_password = user_password;
    world.tg_account = tg_account;
    world.request_id = Some(request_id);
    world.logger = Some(logger);
    world.context = Some(ctx);
    world.user_repository = Some(user_repo);
    world.auth_service = Some(auth_service);
    world.client = Some(client);
    world.tg_server = Some(tg_server);
    world.tg_otp_receive = Some(tg_otp_receive);
    world.password_login_timeout = password_login_timeout;
}

#[given("the database contains test data")]
async fn database_contains_test_data(world: &mut PasswordLoginTimeoutWorld) {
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
    user_repo
        .update(&user)
        .await
        .expect("user role should be updated");

    world.user_id = Some(id);
}

#[when("I authenticate with wrong password 4 times")]
async fn authenticate_as_user_failed(world: &mut PasswordLoginTimeoutWorld) {
    let user_repo = world.user_repository.as_ref().unwrap().clone();
    let request_id = world.request_id.unwrap();
    let tg_account = world.tg_account.clone();

    let otp_request_id = Uuid::new_v4();
    let auth_user_repo = Arc::new(RwLock::new(user_repo.clone()));
    let auth_service = world.auth_service.as_mut().unwrap();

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

    let otp_response = match last_otp {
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

    let mut password_response: Option<Result<AuthResponse, ApiError>> = None;
    for _ in 0..4 {
        password_response = Some(
            auth_service
                .verify_password(otp_response.user_id, "incorrect_password")
                .await,
        );
    }

    world.password_response = password_response;
}

#[then("I should have password login timeout")]
async fn password_login_timeout(world: &mut PasswordLoginTimeoutWorld) {
    let password_response = world.password_response.as_ref().unwrap();
    assert!(password_response.is_err());
    if let Err(e) = password_response {
        assert_eq!(e.code, StatusCode::TooManyRequests);
    }
    world.got_timeout_timestamp = Some(Instant::now());
}

#[when("I try to authenticate again right after")]
async fn authenticate_right_after(world: &mut PasswordLoginTimeoutWorld) {
    let user_repo = world.user_repository.as_ref().unwrap().clone();
    let request_id = world.request_id.unwrap();
    let user_password = world.user_password.clone();
    let tg_account = world.tg_account.clone();

    let otp_request_id = Uuid::new_v4();
    let auth_user_repo = Arc::new(RwLock::new(user_repo.clone()));
    let auth_service = world.auth_service.as_ref().unwrap();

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

    let otp_response = match last_otp {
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

    let password_response = auth_service
        .verify_password(otp_response.user_id, &user_password)
        .await;

    world.password_response = Some(password_response);
}

#[then("I should have password login timeout as well")]
async fn another_password_login_timeout(world: &mut PasswordLoginTimeoutWorld) {
    let password_response = world.password_response.as_ref().unwrap();
    assert!(password_response.is_err());
    if let Err(e) = password_response {
        assert_eq!(e.code, StatusCode::TooManyRequests);
    }
}

#[when("the timeout has passed")]
async fn wait_for_timeout(world: &mut PasswordLoginTimeoutWorld) {
    let got_timeout_timestamp = world.got_timeout_timestamp.unwrap();
    let timeout = world.password_login_timeout;
    sleep_until(got_timeout_timestamp + timeout).await;
}

#[when("I authenticate with correct password")]
async fn authenticated_as_user(world: &mut PasswordLoginTimeoutWorld) {
    let user_repo = world.user_repository.as_ref().unwrap().clone();
    let request_id = world.request_id.unwrap();
    let user_password = world.user_password.clone();
    let tg_account = world.tg_account.clone();

    let otp_request_id = Uuid::new_v4();
    let auth_user_repo = Arc::new(RwLock::new(user_repo.clone()));
    let auth_service = world.auth_service.as_ref().unwrap();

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

    world.is_password_outdated = response.password_outdated;
    world.authenticated_user_id = Some(user_id);
    world.user_role = Some(user_role);
}

#[when("I retrieve my user information")]
async fn retrieve_user_information(world: &mut PasswordLoginTimeoutWorld) {
    let user_repo = world.user_repository.as_ref().unwrap();
    let logger = world.logger.as_ref().unwrap();
    let request_id = world.request_id.unwrap();
    let authenticated_user_id = world.authenticated_user_id.as_ref().unwrap().clone();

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

    world.search_result = Some(search_result);
}

#[then("the user role should be correct")]
async fn user_role_correct(world: &mut PasswordLoginTimeoutWorld) {
    let search_result = world.search_result.as_ref().unwrap();
    let user_role = world.user_role.unwrap();
    match search_result {
        Ok(Some(user)) => {
            world.user = Some(user.clone());
            assert_eq!(user.get_role(), user_role);
        }
        Ok(None) => {
            panic!("User not found");
        }
        Err(e) => {
            panic!("Error retrieving user: {:?}", e);
        }
    }
}
