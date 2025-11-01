#[cfg(test)]
mod unit_tests {
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::use_case_mock_setup;
    use application::use_cases::interfaces::AbstractUseCase;
    use application::use_cases::user::create_user_use_case::CreateUserUseCase;
    use application::use_cases::user::find_user_use_case::FindUserUseCase;
    use application::use_cases::user::remove_user_use_case::RemoveUserUseCase;
    use domain::entities::identifiers::{Identifier, UserID};
    use domain::entities::user::UserRole;
    use domain::repositories::user_repository::MockUserRepository;
    use infrastructure::logging::mock_logger::MockLogger;

    use futures::executor::block_on;
    use uuid::Uuid;

    pub fn common_params<ID: Identifier>() -> (Uuid, MockLogger, MockUserRepository<ID>) {
        let (request_id, logger) = use_case_mock_setup();
        let repo: MockUserRepository<ID> = MockUserRepository::new();
        (request_id, logger, repo)
    }

    #[test]
    fn test_user_create_success() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().once().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let user_creation_request = UserMother::creation_request(*user_id.inner());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let new_user_id = block_on(create_user_use_case.execute(request_id, user_creation_request))
            .expect("Should succeed");

        assert_eq!(new_user_id, user_id);
    }

    #[test]
    fn test_user_create_empty_first_name() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.first_name = Some("".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_create_empty_last_name() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.last_name = Some("".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_create_first_name_too_short() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.first_name = Some("Bo".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_create_last_name_too_short() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.last_name = Some("Bo".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_create_first_name_too_long() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.first_name = Some("thischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpass".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_create_last_name_too_long() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.last_name = Some("thischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpass".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_create_empty_email() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.email = Some("".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_create_incorrect_email() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.email = Some("incorrect_email".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_create_incorrect_phone() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.phone = Some("incorrect_phone".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_create_incorrect_tg_account() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.tg_account = "incorrect_tg_account".to_owned();
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_create_first_name_with_numbers() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.first_name = Some("John123".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_create_last_name_with_numbers() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = UserID::new(1);
            Ok(id)
        });
        let user_id = UserID::new(1);
        let mut user_creation_request = UserMother::creation_request(*user_id.inner());
        user_creation_request.last_name = Some("Smith123".to_owned());
        let create_user_use_case = CreateUserUseCase::new(&repo, &logger);

        let result = block_on(create_user_use_case.execute(request_id, user_creation_request));

        assert!(result.is_err());
    }

    #[test]
    fn test_user_find_success() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_find_by_id()
            .once()
            .return_once(|id| Ok(Some(UserMother::entity(*id.inner()))));
        let find_user_use_case = FindUserUseCase::new(&repo, &logger);
        let user = UserMother::entity(1);
        let expected_user = user.clone();

        let new_user = block_on(find_user_use_case.execute(
            request_id,
            (
                user.get_id().to_owned(),
                user.get_role(),
                user.get_id().to_owned(),
            ),
        ))
        .expect("Should succeed")
        .expect("Should succeed");

        assert!(new_user.eq(&expected_user));
    }

    #[test]
    fn test_user_not_found() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_find_by_id().once().return_once(|_id| Ok(None));
        let find_user_use_case = FindUserUseCase::new(&repo, &logger);
        let user = UserMother::entity(1);

        let found = block_on(find_user_use_case.execute(
            request_id,
            (
                user.get_id().to_owned(),
                user.get_role(),
                user.get_id().to_owned(),
            ),
        ))
        .expect("Should succeed");

        assert_eq!(found.is_none(), true);
    }

    #[test]
    fn test_user_delete() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_delete().once().return_once(|id| Ok(id));
        let user_id = UserID::new(1);
        let remove_use_case = RemoveUserUseCase::new(&repo, &logger);

        let removed_id = block_on(remove_use_case.execute(
            request_id,
            (user_id.clone(), UserRole::Default, user_id.clone()),
        ))
        .expect("Should succeed");

        assert_eq!(removed_id, user_id);
    }
}
