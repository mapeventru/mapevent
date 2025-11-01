#[cfg(test)]
mod unit_tests {
    use crate::utils::object_mothers::subscription_mother::SubscriptionMother;
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::use_case_mock_setup;
    use application::use_cases::interfaces::AbstractUseCase;
    use application::use_cases::subscription::create_subscription_use_case::CreateSubscriptionUseCase;
    use application::use_cases::subscription::find_subscriptions_use_case::FindSubscriptionUseCase;
    use application::use_cases::subscription::remove_subscription_use_case::RemoveSubscriptionUseCase;
    use domain::entities::identifiers::{Identifier, SubscriptionID, UserID};
    use domain::repositories::subscription_repository::MockSubscriptionRepository;
    use infrastructure::logging::mock_logger::MockLogger;

    use futures::executor::block_on;
    use uuid::Uuid;

    pub fn common_params<ID: Identifier>() -> (Uuid, MockLogger, MockSubscriptionRepository<ID>) {
        let (request_id, logger) = use_case_mock_setup();
        let repo = MockSubscriptionRepository::new();
        (request_id, logger, repo)
    }

    #[test]
    fn test_subscription_create_success() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().once().return_once(|_data| {
            let id = SubscriptionID::new(1);
            Ok(id)
        });
        let subscription_id = SubscriptionID::new(1);
        let user_id = UserID::<i32>::new(1);
        let subscription_creation_request =
            SubscriptionMother::event_category_subscription_creation_request(
                *subscription_id.inner(),
            );
        let create_subscription_use_case = CreateSubscriptionUseCase::new(&repo, &logger);

        let new_subscription_id = block_on(create_subscription_use_case.execute(
            request_id,
            (subscription_creation_request, user_id.clone(), user_id),
        ))
        .expect("Should succeed");

        assert_eq!(new_subscription_id, subscription_id);
    }

    #[test]
    fn test_subscription_create_empty_category() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = SubscriptionID::new(1);
            Ok(id)
        });
        let subscription_id = SubscriptionID::new(1);
        let user_id = UserID::<i32>::new(1);
        let mut subscription_creation_request =
            SubscriptionMother::event_category_subscription_creation_request(
                *subscription_id.inner(),
            );
        subscription_creation_request.category = "".to_owned();
        let create_subscription_use_case = CreateSubscriptionUseCase::new(&repo, &logger);

        let result = block_on(create_subscription_use_case.execute(
            request_id,
            (subscription_creation_request, user_id.clone(), user_id),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_subscription_create_incorrect_category() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = SubscriptionID::new(1);
            Ok(id)
        });
        let subscription_id = SubscriptionID::new(1);
        let user_id = UserID::<i32>::new(1);
        let mut subscription_creation_request =
            SubscriptionMother::event_category_subscription_creation_request(
                *subscription_id.inner(),
            );
        subscription_creation_request.category = "incorrect_category".to_owned();
        let create_subscription_use_case = CreateSubscriptionUseCase::new(&repo, &logger);

        let result = block_on(create_subscription_use_case.execute(
            request_id,
            (subscription_creation_request, user_id.clone(), user_id),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_subscription_create_incorrect_user_id() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = SubscriptionID::new(1);
            Ok(id)
        });
        let subscription_id = SubscriptionID::new(1);
        let user_id = UserID::<i32>::new(1);
        let mut subscription_creation_request =
            SubscriptionMother::event_category_subscription_creation_request(
                *subscription_id.inner(),
            );
        subscription_creation_request.user_id = "incorrect_user_id".to_owned();
        let create_subscription_use_case = CreateSubscriptionUseCase::new(&repo, &logger);

        let result = block_on(create_subscription_use_case.execute(
            request_id,
            (subscription_creation_request, user_id.clone(), user_id),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_subscription_create_incorrect_target_id() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = SubscriptionID::new(1);
            Ok(id)
        });
        let subscription_id = SubscriptionID::new(1);
        let user_id = UserID::<i32>::new(1);
        let mut subscription_creation_request =
            SubscriptionMother::event_category_subscription_creation_request(
                *subscription_id.inner(),
            );
        subscription_creation_request.target_id = "incorrect_target_id".to_owned();
        let create_subscription_use_case = CreateSubscriptionUseCase::new(&repo, &logger);

        let result = block_on(create_subscription_use_case.execute(
            request_id,
            (subscription_creation_request, user_id.clone(), user_id),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_subscription_find_success() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_find_by_id().once().return_once(|id| {
            Ok(Some(SubscriptionMother::event_category_subscription(
                *id.inner(),
            )))
        });
        let subscription_id = SubscriptionID::new(1);
        let user = UserMother::entity(1);
        let expected_subscription = SubscriptionMother::event_category_subscription(1);
        let find_subscription_use_case = FindSubscriptionUseCase::new(&repo, &logger);

        let new_subscription = block_on(find_subscription_use_case.execute(
            request_id,
            (
                subscription_id,
                user.get_role(),
                user.get_id().to_owned(),
                user.get_id().to_owned(),
            ),
        ))
        .expect("Should succeed")
        .expect("Should succeed");

        assert!(new_subscription.eq(&expected_subscription));
    }

    #[test]
    fn test_subscription_not_found() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_find_by_id().once().return_once(|_id| Ok(None));
        let subscription_id = SubscriptionID::new(1);
        let user = UserMother::entity(1);
        let find_subscription_use_case = FindSubscriptionUseCase::new(&repo, &logger);

        let new_subscription = block_on(find_subscription_use_case.execute(
            request_id,
            (
                subscription_id,
                user.get_role(),
                user.get_id().to_owned(),
                user.get_id().to_owned(),
            ),
        ))
        .expect("Should succeed");

        assert!(new_subscription.is_none());
    }

    #[test]
    fn test_subscription_delete() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_delete().once().return_once(|id| Ok(id));
        let subscription_id = SubscriptionID::new(1);
        let user = UserMother::entity(1);
        let remove_use_case = RemoveSubscriptionUseCase::new(&repo, &logger);

        let removed_id = block_on(remove_use_case.execute(
            request_id,
            (
                subscription_id.clone(),
                user.get_role(),
                user.get_id().to_owned(),
                user.get_id().to_owned(),
            ),
        ))
        .expect("Should succeed");

        assert_eq!(removed_id, subscription_id);
    }
}
