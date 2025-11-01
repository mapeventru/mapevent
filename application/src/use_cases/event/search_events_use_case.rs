use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::{
        event::{CoordinateFilterSanitized, Event, EventFilter, EventFilterSanitized},
        identifiers::Identifier,
        pagination::PaginationRequestSanitized,
    },
    errors::{ApiError, ErrorHandlingUtils},
    repositories::event_repository::EventRepository,
};
// use serde::Serialize;
use std::marker::PhantomData;
use uuid::Uuid;

// #[derive(Clone, Debug, Serialize)]
// pub struct SearchEventResult<ID: Identifier> {
//     pub events: Vec<Event<ID>>,
//     pub page_size: u64,
// }

pub struct SearchEventsUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    event_repository: &'a R,
    logger: &'b L,
    id: PhantomData<ID>,
}

impl<'a, 'b, ID, R, L> SearchEventsUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    pub fn new(event_repository: &'a R, logger: &'b L) -> Self {
        SearchEventsUseCase {
            event_repository,
            logger,
            id: PhantomData,
        }
    }
}

#[async_trait]
impl<'a, 'b, ID, R, L> AbstractUseCase<(EventFilter<ID>, f64, u64), Vec<Event<ID>>>
    for SearchEventsUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    async fn execute(
        &self,
        request_id: Uuid,
        (filter, max_distance_km, max_page_size): (EventFilter<ID>, f64, u64),
    ) -> Result<Vec<Event<ID>>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Events search request with filter: {:?}", filter),
        );
        let EventFilter::<ID> {
            datetime_filter,
            coordinate_filter,
            category_filter,
            location_filter,
            pagination,
        } = filter;
        let sanitized_coordinate_filter =
            CoordinateFilterSanitized::new(coordinate_filter, max_distance_km);
        let pagination_sanitized = match PaginationRequestSanitized::new(pagination, max_page_size)
        {
            Ok(pagination) => pagination,
            Err(e) => {
                let err_msg = format!("Failed to search events: {}", e);
                self.logger.warn(request_id, &err_msg);
                return Err(ErrorHandlingUtils::client_error(&err_msg, None));
            }
        };
        // let page_size = pagination_sanitized.get_page_size();
        let filter_sanitized = EventFilterSanitized {
            datetime_filter: datetime_filter,
            coordinate_filter: sanitized_coordinate_filter,
            category_filter: category_filter,
            location_filter: location_filter,
            pagination: pagination_sanitized,
        };
        let result_events = self.event_repository.search_events(&filter_sanitized).await;
        match result_events {
            Ok(events) => {
                self.logger.info(
                    request_id,
                    &format!("Successful search of events: {}", events.len()),
                );
                Ok(events)
            }
            Err(e) => {
                let err_msg = format!("Failed to search events: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
