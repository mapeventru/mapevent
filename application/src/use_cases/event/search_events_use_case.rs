use crate::{logging::logger::Logger, use_cases::interfaces::AbstractUseCase};
use async_trait::async_trait;
use domain::{
    entities::{
        event::{Event, EventFilter},
        identifiers::Identifier,
    },
    errors::{ApiError, ErrorHandlingUtils},
    repositories::event_repository::EventRepository,
};
use std::marker::PhantomData;
use uuid::Uuid;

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
impl<'a, 'b, ID, R, L> AbstractUseCase<(f64, usize, EventFilter<ID>), Vec<Event<ID>>>
    for SearchEventsUseCase<'a, 'b, ID, R, L>
where
    ID: Identifier,
    R: EventRepository<ID>,
    L: Logger,
{
    async fn execute(
        &self,
        request_id: Uuid,
        (max_radius_km, max_page_size, mut filter): (f64, usize, EventFilter<ID>),
    ) -> Result<Vec<Event<ID>>, ApiError> {
        self.logger.info(
            request_id,
            &format!("Events search request with filter: {:?}", filter),
        );
        if let Some(ref mut distance_km) = filter.coordinate_filter.distance_km {
            *distance_km = f64::min(*distance_km, max_radius_km);
        } else {
            filter.coordinate_filter.distance_km = Some(max_radius_km);
        }
        filter.page_size = usize::max(filter.page_size, max_page_size);
        let result_events = self.event_repository.search_events(&filter).await;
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
