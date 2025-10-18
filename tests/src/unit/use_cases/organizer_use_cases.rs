#[cfg(test)]
mod unit_tests {
    use crate::utils::object_mothers::organizer_mother::OrganizerMother;
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::use_case_mock_setup;
    use application::use_cases::interfaces::AbstractUseCase;
    use application::use_cases::organizer::create_organizer_use_case::CreateOrganizerUseCase;
    use application::use_cases::organizer::find_organizer_use_case::FindOrganizerUseCase;
    use domain::entities::identifiers::{Identifier, OrganizerID};
    use domain::entities::user::{User, UserRole};
    use domain::repositories::organizer_repository::MockOrganizerRepository;
    use infrastructure::logging::mock_logger::MockLogger;

    use futures::executor::block_on;
    use uuid::Uuid;

    pub fn common_params<ID: Identifier>() -> (Uuid, MockLogger, MockOrganizerRepository<ID>) {
        let (request_id, logger) = use_case_mock_setup();
        let repo = MockOrganizerRepository::new();
        (request_id, logger, repo)
    }

    #[test]
    fn test_organizer_create_success() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().once().return_once(|_data| {
            let id = OrganizerID::new(1);
            Ok(id)
        });
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let organizer_id = OrganizerID::new(1);
        let organizer_creation_request =
            OrganizerMother::<i32>::creation_request(*organizer_id.inner());
        let create_organizer_use_case = CreateOrganizerUseCase::new(&repo, &logger);

        let new_organizer_id = block_on(create_organizer_use_case.execute(
            request_id,
            (
                organizer_creation_request.clone(),
                user,
                User::<i32>::DEFAULT_RATING,
            ),
        ))
        .expect("Should succeed");

        assert_eq!(new_organizer_id, organizer_id);
    }

    #[test]
    fn test_organizer_create_empty_name() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = OrganizerID::new(1);
            Ok(id)
        });
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let organizer_id = OrganizerID::new(1);
        let mut organizer_creation_request =
            OrganizerMother::<i32>::creation_request(*organizer_id.inner());
        organizer_creation_request.name = "".to_owned();
        let create_organizer_use_case = CreateOrganizerUseCase::new(&repo, &logger);

        let result = block_on(create_organizer_use_case.execute(
            request_id,
            (
                organizer_creation_request.clone(),
                user,
                User::<i32>::DEFAULT_RATING,
            ),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_organizer_create_name_too_short() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = OrganizerID::new(1);
            Ok(id)
        });
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let organizer_id = OrganizerID::new(1);
        let mut organizer_creation_request =
            OrganizerMother::<i32>::creation_request(*organizer_id.inner());
        organizer_creation_request.name = "Bo".to_owned();
        let create_organizer_use_case = CreateOrganizerUseCase::new(&repo, &logger);

        let result = block_on(create_organizer_use_case.execute(
            request_id,
            (
                organizer_creation_request.clone(),
                user,
                User::<i32>::DEFAULT_RATING,
            ),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_organizer_create_name_too_long() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = OrganizerID::new(1);
            Ok(id)
        });
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let organizer_id = OrganizerID::new(1);
        let mut organizer_creation_request =
            OrganizerMother::<i32>::creation_request(*organizer_id.inner());
        organizer_creation_request.name = "thischaractersusernamethatpassnot".to_owned();
        let create_organizer_use_case = CreateOrganizerUseCase::new(&repo, &logger);

        let result = block_on(create_organizer_use_case.execute(
            request_id,
            (
                organizer_creation_request.clone(),
                user,
                User::<i32>::DEFAULT_RATING,
            ),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_organizer_create_name_with_extra_symbols() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|_data| {
            let id = OrganizerID::new(1);
            Ok(id)
        });
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let organizer_id = OrganizerID::new(1);
        let mut organizer_creation_request =
            OrganizerMother::<i32>::creation_request(*organizer_id.inner());
        organizer_creation_request.name = "Abc123#!?".to_owned();
        let create_organizer_use_case = CreateOrganizerUseCase::new(&repo, &logger);

        let result = block_on(create_organizer_use_case.execute(
            request_id,
            (
                organizer_creation_request.clone(),
                user,
                User::<i32>::DEFAULT_RATING,
            ),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_organizer_find_success() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_find_by_id()
            .once()
            .return_once(|id| Ok(Some(OrganizerMother::entity(*id.inner()))));
        let find_organizer_use_case = FindOrganizerUseCase::new(&repo, &logger);
        let organizer_id = OrganizerID::new(1);
        let expected_organizer = OrganizerMother::<i32>::entity(*organizer_id.inner());

        let new_organizer = block_on(find_organizer_use_case.execute(request_id, organizer_id))
            .expect("Should succeed")
            .expect("Should succeed");

        assert!(new_organizer.eq(&expected_organizer));
    }

    #[test]
    fn test_organizer_not_found() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_find_by_id().once().return_once(|_id| Ok(None));
        let find_organizer_use_case = FindOrganizerUseCase::new(&repo, &logger);
        let organizer_id = OrganizerID::new(1);

        let found = block_on(find_organizer_use_case.execute(request_id, organizer_id))
            .expect("Should succeed");

        assert_eq!(found.is_none(), true);
    }
}
