use crate::utils::generators::FakeEntity;
use domain::{
    dto::{
        commands::subscription::SubscriptionCreationData,
        requests::subscription::SubscriptionCreationRequest,
    },
    entities::{
        identifiers::{Identifier, SubscriptionID},
        subscription::Subscription,
    },
};

use std::marker::PhantomData;

pub struct SubscriptionMother<ID: Identifier> {
    id: PhantomData<ID>,
}

impl<ID: Identifier> SubscriptionMother<ID> {
    pub fn random_example(id: ID) -> Subscription<ID> {
        Subscription::generate(id)
    }
    pub fn event_category_subscription_creation_request(id: ID) -> SubscriptionCreationRequest {
        SubscriptionCreationRequest::new(
            "EventCategory".to_owned(),
            format!("{:#?}", id),
            format!("{:#?}", id),
        )
    }
    pub fn event_category_subscription_creation_data(id: ID) -> SubscriptionCreationData<ID> {
        let request = Self::event_category_subscription_creation_request(id);
        SubscriptionCreationData::from_request(request).unwrap()
    }
    pub fn event_category_subscription(id: ID) -> Subscription<ID> {
        let creation_data = Self::event_category_subscription_creation_data(id.clone());
        Subscription::new(
            SubscriptionID::new(id),
            creation_data.user_id,
            creation_data.target_id,
        )
    }
}
