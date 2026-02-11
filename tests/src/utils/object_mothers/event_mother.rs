use crate::utils::generators::FakeEntity;
use chrono::{Duration, Utc};
use domain::{
    dto::{commands::event::EventCreationData, requests::event::EventCreationRequest},
    entities::{
        event::Event,
        identifiers::{EventID, Identifier, UserID},
    },
};

use std::marker::PhantomData;

pub struct EventMother<ID: Identifier> {
    id: PhantomData<ID>,
}

impl<ID: Identifier> EventMother<ID> {
    pub fn random_example(id: ID) -> Event<ID> {
        Event::generate(id)
    }
    pub fn event_creation_request(id: ID) -> EventCreationRequest {
        let start_datetime: chrono::DateTime<Utc> = "2025-09-12T23:38:45.0Z".parse().unwrap();
        let end_datetime = start_datetime + Duration::days(3650);
        let creation_request = EventCreationRequest::new(
            format!("Event #{:#?}", id),
            "Some event description".to_owned(),
            // format!("{:#?}", id),
            format!("{:#?}", id),
            format!("{:#?}", id),
            vec!["1".to_owned(), "2".to_owned()],
            45.0,
            60.0,
            start_datetime.to_rfc3339(),
            end_datetime.to_rfc3339(),
            "/path/to/image".to_owned(),
        );
        creation_request
    }
    pub fn event_creation_data(id: ID) -> EventCreationData<ID> {
        let request = Self::event_creation_request(id);
        EventCreationData::from_request(request).unwrap()
    }
    pub fn event(id: ID, user_id: UserID<ID>) -> Event<ID> {
        let creation_data = Self::event_creation_data(id.clone());
        Event::new(EventID::new(id), creation_data, user_id)
    }
}

// use crate::{generators::FakeEntity, object_mothers::ObjectMother};
// use domain::entities::{event::Event, identifiers::Identifier};

// impl<ID: Identifier> ObjectMother<ID> for Event<ID> {
//     fn random_example(id: ID) -> Event<ID> {
//         Event::generate(id)
//     }
// }
