#[cfg(test)]
mod unit_tests {
    use crate::utils::object_mothers::location_mother::LocationMother;
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::use_case_mock_setup;
    use application::use_cases::interfaces::AbstractUseCase;
    use application::use_cases::location::create_location_use_case::CreateLocationUseCase;
    use application::use_cases::location::find_location_use_case::FindLocationUseCase;
    use domain::entities::identifiers::{Identifier, LocationID};
    use domain::entities::location::Location;
    use domain::entities::user::{User, UserRole};
    use domain::repositories::location_repository::MockLocationRepository;
    use infrastructure::logging::mock_logger::MockLogger;

    use futures::executor::block_on;
    use uuid::Uuid;

    pub fn common_params<ID: Identifier>() -> (Uuid, MockLogger, MockLocationRepository<ID>) {
        let (request_id, logger) = use_case_mock_setup();
        let repo = MockLocationRepository::new();
        (request_id, logger, repo)
    }

    #[test]
    fn test_location_create_success() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().once().return_once(|data| {
            let id = LocationID::new(0);
            _ = Location::new(id.clone(), data.address, data.coordinates);
            Ok(id)
        });
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let creation_request = LocationMother::creation_request(0 as usize);
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let new_location_id = block_on(create_event_use_case.execute(
            request_id,
            (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
        ))
        .expect("Should succeed");

        assert_eq!(new_location_id, 0.into());
    }

    #[test]
    fn test_location_create_empty_address() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|data| {
            let id = LocationID::new(0);
            _ = Location::new(id.clone(), data.address, data.coordinates);
            Ok(id)
        });
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let mut creation_request = LocationMother::creation_request(0 as usize);
        creation_request.address = "".to_owned();
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let result = block_on(create_event_use_case.execute(
            request_id,
            (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_location_create_latitude_underflow() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|data| {
            let id = LocationID::new(0);
            _ = Location::new(id.clone(), data.address, data.coordinates);
            Ok(id)
        });
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let mut creation_request = LocationMother::creation_request(0 as usize);
        creation_request.latitude = "-91".to_owned();
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let result = block_on(create_event_use_case.execute(
            request_id,
            (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_location_create_latitude_overflow() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|data| {
            let id = LocationID::new(0);
            _ = Location::new(id.clone(), data.address, data.coordinates);
            Ok(id)
        });
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let mut creation_request = LocationMother::creation_request(0 as usize);
        creation_request.latitude = "91".to_owned();
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let result = block_on(create_event_use_case.execute(
            request_id,
            (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_location_create_longitude_underflow() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|data| {
            let id = LocationID::new(0);
            _ = Location::new(id.clone(), data.address, data.coordinates);
            Ok(id)
        });
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let mut creation_request = LocationMother::creation_request(0 as usize);
        creation_request.longitude = "-181".to_owned();
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let result = block_on(create_event_use_case.execute(
            request_id,
            (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_location_create_longitude_overflow() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_create().never().return_once(|data| {
            let id = LocationID::new(0);
            _ = Location::new(id.clone(), data.address, data.coordinates);
            Ok(id)
        });
        let mut user = UserMother::entity(1);
        user.set_role(UserRole::Moderator);
        let mut creation_request = LocationMother::creation_request(0 as usize);
        creation_request.longitude = "181".to_owned();
        let create_event_use_case = CreateLocationUseCase::new(&repo, &logger);

        let result = block_on(create_event_use_case.execute(
            request_id,
            (creation_request.clone(), user, User::<i32>::DEFAULT_RATING),
        ));

        assert!(result.is_err());
    }

    #[test]
    fn test_location_find_success() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_find_by_id().once().return_once(|id| {
            if id == LocationID::new(1) {
                Ok(Some(LocationMother::location(1)))
            } else {
                Ok(None)
            }
        });
        let expected_location = LocationMother::location(1);
        let find_location_use_case = FindLocationUseCase::new(&repo, &logger);

        let new_location = block_on(find_location_use_case.execute(request_id, 1.into()))
            .expect("Should succeed")
            .expect("Should succeed");

        assert!(new_location.eq(&expected_location));
    }

    #[test]
    fn test_location_not_found() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_find_by_id().once().return_once(|id| {
            if id == LocationID::new(1) {
                Ok(Some(LocationMother::location(1)))
            } else {
                Ok(None)
            }
        });
        let use_case = FindLocationUseCase::new(&repo, &logger);

        let found =
            block_on(use_case.execute(request_id, LocationID::new(2))).expect("Should succeed");

        assert_eq!(found.is_none(), true);
    }

    #[test]
    fn test_location_find_empty_repo() {
        let (request_id, logger, mut repo) = common_params();
        repo.expect_find_by_id().once().return_once(|_id| Ok(None));
        let use_case = FindLocationUseCase::new(&repo, &logger);

        let found =
            block_on(use_case.execute(request_id, LocationID::new(1))).expect("Should succeed");

        assert_eq!(found.is_none(), true);
    }
}
