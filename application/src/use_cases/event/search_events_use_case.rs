use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::{
        event::{CoordinateFilterSanitized, Event, EventFilter, EventFilterSanitized},
        identifiers::Identifier,
        pagination::{PaginationRequestSanitized, PaginationResponse},
    },
    errors::{ApiError, ErrorHandlingUtils},
    repositories::event_repository::EventRepository,
};
use serde::Serialize;
use std::marker::PhantomData;
use uuid::Uuid;

#[derive(Serialize)]
pub struct SearchEventsResults<ID: Identifier> {
    pub events: Vec<Event<ID>>,
    pub pagination: PaginationResponse,
}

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
impl<'a, 'b, ID, R, L> AbstractUseCase<(EventFilter<ID>, f64, u64), SearchEventsResults<ID>>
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
    ) -> Result<SearchEventsResults<ID>, ApiError> {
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
        let current_page_number = pagination_sanitized.get_current_page();
        let filter_sanitized = EventFilterSanitized {
            datetime_filter: datetime_filter,
            coordinate_filter: sanitized_coordinate_filter,
            category_filter: category_filter,
            location_filter: location_filter,
            pagination: pagination_sanitized,
        };
        let result_events = self.event_repository.search_events(&filter_sanitized).await;
        match result_events {
            Ok((events, last_page_number)) => {
                self.logger.info(
                    request_id,
                    &format!("Successful search of events: {}", events.len()),
                );
                let pagination = PaginationResponse {
                    current_page: current_page_number,
                    last_page: last_page_number,
                };
                let results = SearchEventsResults { events, pagination };
                Ok(results)
            }
            Err(e) => {
                let err_msg = format!("Failed to search events: {}", e);
                self.logger.warn(request_id, &err_msg);
                Err(ErrorHandlingUtils::application_error(&err_msg, Some(e)))
            }
        }
    }
}
