#[cfg(test)]
mod unit_tests {
    use crate::utils::object_mothers::event_mother::EventMother;
    use crate::utils::object_mothers::user_mother::UserMother;
    use crate::utils::use_case_mock_setup;
    use application::use_cases::event::create_event_use_case::CreateEventUseCase;
    use application::use_cases::event::find_event_use_case::FindEventUseCase;
    use application::use_cases::event::remove_event_use_case::RemoveEventUseCase;
    use application::use_cases::event::search_events_use_case::SearchEventsUseCase;
    use application::use_cases::interfaces::AbstractUseCase;
    use domain::entities::coordinates::{Coordinates, Latitude, Longitude};
    use domain::entities::event::{CategoryFilter, CoordinateFilter, EventFilter};
    use domain::entities::identifiers::{CategoryID, EventID, Identifier, UserID};
    use domain::entities::pagination::PaginationRequest;
    use domain::entities::user::UserRole;
    use domain::repositories::event_repository::MockEventRepository;
    use infrastructure::logging::mock_logger::MockLogger;

    use futures::executor::block_on;
    use std::collections::HashSet;
    use uuid::Uuid;

    pub fn common_params<ID: Identifier>() -> (Uuid, MockLogger, MockEventRepository<ID>) {
        let (request_id, logger) = use_case_mock_setup();
        let repo = MockEventRepository::new();
        (request_id, logger, repo)
    }

    #[test]
    fn test_event_create_success() {
        let (request_id, logger, mut event_repo) = common_params();
        event_repo
            .expect_create()
            .once()
            .return_once(|_e, user_id| {
                if user_id == UserID::new(1) {
                    Ok(EventID::new(0))
                } else {
                    panic!("Incorrect UserID")
                }
            });
        let event_creation_request = EventMother::event_creation_request(0);
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let new_event_id = block_on(
            create_event_use_case.execute(request_id, (event_creation_request, ad_agent, 100)),
        )
        .expect("Should succeed");

        assert_eq!(new_event_id, 0.into());
    }

    #[test]
    fn test_event_create_empty_title() {
        let (request_id, logger, mut event_repo) = common_params();
        event_repo
            .expect_create()
            .never()
            .return_once(|_em, user_id| {
                if user_id == UserID::new(1) {
                    Ok(EventID::new(0))
                } else {
                    panic!("Incorrect UserID")
                }
            });
        let mut event_creation_request = EventMother::event_creation_request(0);
        event_creation_request.title = "".to_owned();
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = block_on(
            create_event_use_case.execute(request_id, (event_creation_request, ad_agent, 100)),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_event_create_empty_description() {
        let (request_id, logger, mut event_repo) = common_params();
        event_repo
            .expect_create()
            .never()
            .return_once(|_e, user_id| {
                if user_id == UserID::new(1) {
                    Ok(EventID::new(0))
                } else {
                    panic!("Incorrect UserID")
                }
            });
        let mut event_creation_request = EventMother::event_creation_request(0);
        event_creation_request.description = "".to_owned();
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = block_on(
            create_event_use_case.execute(request_id, (event_creation_request, ad_agent, 100)),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_event_create_latitude_underflow() {
        let (request_id, logger, mut event_repo) = common_params();
        event_repo
            .expect_create()
            .never()
            .return_once(|_e, user_id| {
                if user_id == UserID::new(1) {
                    Ok(EventID::new(0))
                } else {
                    panic!("Incorrect UserID")
                }
            });
        let mut event_creation_request = EventMother::event_creation_request(0);
        event_creation_request.latitude = -91.0;
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = block_on(
            create_event_use_case.execute(request_id, (event_creation_request, ad_agent, 100)),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_event_create_latitude_overflow() {
        let (request_id, logger, mut event_repo) = common_params();
        event_repo
            .expect_create()
            .never()
            .return_once(|_e, user_id| {
                if user_id == UserID::new(1) {
                    Ok(EventID::new(0))
                } else {
                    panic!("Incorrect UserID")
                }
            });
        let mut event_creation_request = EventMother::event_creation_request(0);
        event_creation_request.latitude = 91.0;
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = block_on(
            create_event_use_case.execute(request_id, (event_creation_request, ad_agent, 100)),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_event_create_longitude_underflow() {
        let (request_id, logger, mut event_repo) = common_params();
        event_repo
            .expect_create()
            .never()
            .return_once(|_e, user_id| {
                if user_id == UserID::new(1) {
                    Ok(EventID::new(0))
                } else {
                    panic!("Incorrect UserID")
                }
            });
        let mut event_creation_request = EventMother::event_creation_request(0);
        event_creation_request.longitude = -181.0;
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = block_on(
            create_event_use_case.execute(request_id, (event_creation_request, ad_agent, 100)),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_event_create_longitude_overflow() {
        let (request_id, logger, mut event_repo) = common_params();
        event_repo
            .expect_create()
            .never()
            .return_once(|_e, user_id| {
                if user_id == UserID::new(1) {
                    Ok(EventID::new(0))
                } else {
                    panic!("Incorrect UserID")
                }
            });
        let mut event_creation_request = EventMother::event_creation_request(0);
        event_creation_request.longitude = 181.0;
        let create_event_use_case = CreateEventUseCase::new(&event_repo, &logger);
        let mut ad_agent = UserMother::entity(1.into());
        ad_agent.set_role(UserRole::AdAgent);

        let result = block_on(
            create_event_use_case.execute(request_id, (event_creation_request, ad_agent, 100)),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_event_create_end_time_before_start_time() {
        let (request_id, logger, mut event_repo) = common_params();
        event_repo
            .expect_create()
            .never()
            .return_once(|_e, user_id| {
                if user_id == UserID::new(1) {
                    Ok(EventID::new(0))
                } else {
                    panic!("Incorrect UserID")
                }
            });
        let mut event_creation_request = EventMother::event_creation_request(0);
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

        let result = block_on(
            create_event_use_case.execute(request_id, (event_creation_request, ad_agent, 100)),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_event_find_success() {
        let (request_id, logger, mut event_repo) = common_params();
        let user_id = UserID::new(1);
        let expected_event = EventMother::event(0, user_id.clone());
        event_repo
            .expect_find_by_id()
            .once()
            .return_once(move |_e| Ok(Some(EventMother::event(0, user_id))));
        let find_event_use_case = FindEventUseCase::new(&event_repo, &logger);

        let new_event = block_on(find_event_use_case.execute(request_id, 0.into()))
            .expect("Should succeed")
            .expect("Should succeed");

        assert!(new_event.eq(&expected_event));
    }

    #[test]
    fn test_event_search_success() {
        let (request_id, logger, mut event_repo) = common_params();
        let user_id = UserID::new(1);
        let expected_event = EventMother::event(0, user_id.clone());
        event_repo
            .expect_search_events()
            .once()
            .return_once(move |filter| {
                let res = vec![EventMother::event(0, user_id)];
                if let Some(category_filer) = &filter.category_filter {
                    let intersection = res[0]
                        .get_category_ids()
                        .intersection(&category_filer.category_ids);
                    if intersection.into_iter().next().is_none() {
                        return Ok((vec![], 0));
                    }
                    let target_coordinates = &filter.coordinate_filter.target_coordinates;
                    let distance_km = filter.coordinate_filter.distance_km;
                    let event_coordinates = res[0].get_coordinates();
                    if !event_coordinates.in_distance(target_coordinates, distance_km) {
                        return Ok((vec![], 0));
                    }
                    return Ok((res, 0));
                }
                Ok((vec![], 0))
            });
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
        let find_use_case = SearchEventsUseCase::new(&event_repo, &logger);

        let search_result = block_on(find_use_case.execute(request_id, (filter, 50.0, 100)))
            .expect("Should succeed");

        assert_eq!(search_result.events.len(), 1);
        let found_event = search_result.events.first().unwrap();
        assert!(found_event.eq(&expected_event));
    }

    #[test]
    fn test_event_delete() {
        let (request_id, logger, mut event_repo) = common_params();
        event_repo.expect_delete().once().return_once(|id| Ok(id));
        let remove_use_case = RemoveEventUseCase::new(&event_repo, &logger);

        let removed_id =
            block_on(remove_use_case.execute(request_id, (UserRole::Moderator, 0.into())))
                .expect("Should succeed");

        assert_eq!(removed_id, 0.into());
    }

    #[test]
    fn test_event_search_not_found() {
        let (request_id, logger, mut event_repo) = common_params();
        let user_id = UserID::new(1);
        event_repo
            .expect_search_events()
            .once()
            .return_once(move |filter| {
                let res = vec![EventMother::event(0, user_id)];
                if let Some(category_filer) = &filter.category_filter {
                    let intersection = res[0]
                        .get_category_ids()
                        .intersection(&category_filer.category_ids);
                    if intersection.into_iter().next().is_none() {
                        return Ok((vec![], 0));
                    }
                    let target_coordinates = &filter.coordinate_filter.target_coordinates;
                    let distance_km = filter.coordinate_filter.distance_km;
                    let event_coordinates = res[0].get_coordinates();
                    if !event_coordinates.in_distance(target_coordinates, distance_km) {
                        return Ok((vec![], 0));
                    }
                    return Ok((res, 1));
                }
                Ok((vec![], 1))
            });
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
        let find_use_case = SearchEventsUseCase::new(&event_repo, &logger);

        let search_result = block_on(find_use_case.execute(request_id, (filter, 50.0, 100)))
            .expect("Should succeed");

        assert_eq!(search_result.events.is_empty(), true);
    }
}
