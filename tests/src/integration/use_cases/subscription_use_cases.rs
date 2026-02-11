#[cfg(test)]
mod integration_tests {
    use crate::utils::object_mothers::subscription_mother::SubscriptionMother;
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::{use_case_mock_setup, TestContext};
    use application::use_cases::interfaces::AbstractUseCase;
    use application::use_cases::subscription::create_subscription_use_case::CreateSubscriptionUseCase;
    use application::use_cases::subscription::find_subscriptions_use_case::FindSubscriptionUseCase;
    use application::use_cases::subscription::remove_subscription_use_case::RemoveSubscriptionUseCase;
    use domain::entities::identifiers::{SubscriptionID, UserID};
    use domain::repositories::subscription_repository::SubscriptionRepository;
    use domain::repositories::user_repository::UserRepository;
    use infrastructure::logging::mock_logger::MockLogger;
    use infrastructure::repositories::seaorm::seaorm_subscription_repository::SeaormSubscriptionRepository;

    use infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository;
    use sea_orm::DatabaseConnection;
    use uuid::Uuid;

    pub async fn common_params() -> (Uuid, MockLogger, SeaormSubscriptionRepository, TestContext) {
        let (request_id, logger) = use_case_mock_setup();
        let ctx = TestContext::new(".").await;
        let repo = SeaormSubscriptionRepository::new(ctx.conn.clone());
        (request_id, logger, repo, ctx)
    }

    pub async fn fill_db(conn: &DatabaseConnection) {
        let user_repo = SeaormUserRepository::new(conn.clone());
        let user_creation_data = UserMother::creation_data(1);
        user_repo.create(user_creation_data).await.unwrap();
    }

    pub async fn fill_db_with_subscription(conn: &DatabaseConnection) {
        fill_db(conn).await;
        let subscription_repo = SeaormSubscriptionRepository::new(conn.clone());
        let subscription_creation_data =
            SubscriptionMother::event_category_subscription_creation_data(1);
        subscription_repo
            .create(subscription_creation_data)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn test_subscription_create_success() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let subscription_id = SubscriptionID::new(1);
        let subscription_creation_request =
            SubscriptionMother::event_category_subscription_creation_request(
                *subscription_id.inner(),
            );
        let user_id = UserID::<i32>::new(1);
        let create_subscription_use_case = CreateSubscriptionUseCase::new(&repo, &logger);

        let new_subscription_id = create_subscription_use_case
            .execute(
                request_id,
                (subscription_creation_request, user_id.clone(), user_id),
            )
            .await
            .expect("Should succeed");

        assert_eq!(new_subscription_id, subscription_id);
    }

    #[tokio::test]
    async fn test_subscription_create_empty_category() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let subscription_id = SubscriptionID::new(1);
        let user_id = UserID::<i32>::new(1);
        let mut subscription_creation_request =
            SubscriptionMother::event_category_subscription_creation_request(
                *subscription_id.inner(),
            );
        subscription_creation_request.category = "".to_owned();
        let create_subscription_use_case = CreateSubscriptionUseCase::new(&repo, &logger);

        let result = create_subscription_use_case
            .execute(
                request_id,
                (subscription_creation_request, user_id.clone(), user_id),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_subscription_create_incorrect_category() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let subscription_id = SubscriptionID::new(1);
        let user_id = UserID::<i32>::new(1);
        let mut subscription_creation_request =
            SubscriptionMother::event_category_subscription_creation_request(
                *subscription_id.inner(),
            );
        subscription_creation_request.category = "incorrect_category".to_owned();
        let create_subscription_use_case = CreateSubscriptionUseCase::new(&repo, &logger);

        let result = create_subscription_use_case
            .execute(
                request_id,
                (subscription_creation_request, user_id.clone(), user_id),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_subscription_create_incorrect_user_id() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let subscription_id = SubscriptionID::new(1);
        let user_id = UserID::<i32>::new(1);
        let mut subscription_creation_request =
            SubscriptionMother::event_category_subscription_creation_request(
                *subscription_id.inner(),
            );
        subscription_creation_request.user_id = "incorrect_user_id".to_owned();
        let create_subscription_use_case = CreateSubscriptionUseCase::new(&repo, &logger);

        let result = create_subscription_use_case
            .execute(
                request_id,
                (subscription_creation_request, user_id.clone(), user_id),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_subscription_create_incorrect_target_id() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let subscription_id = SubscriptionID::new(1);
        let user_id = UserID::<i32>::new(1);
        let mut subscription_creation_request =
            SubscriptionMother::event_category_subscription_creation_request(
                *subscription_id.inner(),
            );
        subscription_creation_request.target_id = "incorrect_target_id".to_owned();
        let create_subscription_use_case = CreateSubscriptionUseCase::new(&repo, &logger);

        let result = create_subscription_use_case
            .execute(
                request_id,
                (subscription_creation_request, user_id.clone(), user_id),
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_subscription_find_success() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db_with_subscription(&ctx.conn).await;
        let subscription_id = SubscriptionID::new(1);
        let user = UserMother::entity(1);
        let expected_subscription = SubscriptionMother::event_category_subscription(1);
        let find_subscription_use_case = FindSubscriptionUseCase::new(&repo, &logger);

        let new_subscription = find_subscription_use_case
            .execute(
                request_id,
                (
                    subscription_id,
                    user.get_role(),
                    user.get_id().to_owned(),
                    user.get_id().to_owned(),
                ),
            )
            .await
            .expect("Should succeed")
            .expect("Should succeed");

        assert!(new_subscription.eq(&expected_subscription));
    }

    #[tokio::test]
    async fn test_subscription_not_found() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let subscription_id = SubscriptionID::new(1);
        let user = UserMother::entity(1);
        let find_subscription_use_case = FindSubscriptionUseCase::new(&repo, &logger);

        let new_subscription = find_subscription_use_case
            .execute(
                request_id,
                (
                    subscription_id,
                    user.get_role(),
                    user.get_id().to_owned(),
                    user.get_id().to_owned(),
                ),
            )
            .await
            .expect("Should succeed");

        assert!(new_subscription.is_none());
    }

    #[tokio::test]
    async fn test_subscription_delete() {
        let (request_id, logger, repo, ctx) = common_params().await;
        fill_db(&ctx.conn).await;
        let subscription_id = SubscriptionID::new(1);
        let user = UserMother::entity(1);
        let remove_use_case = RemoveSubscriptionUseCase::new(&repo, &logger);

        let removed_id = remove_use_case
            .execute(
                request_id,
                (
                    subscription_id.clone(),
                    user.get_role(),
                    user.get_id().to_owned(),
                    user.get_id().to_owned(),
                ),
            )
            .await
            .expect("Should succeed");

        assert_eq!(removed_id, subscription_id);
    }
}
