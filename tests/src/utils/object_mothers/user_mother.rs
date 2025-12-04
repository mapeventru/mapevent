use crate::utils::generators::FakeEntity;
use domain::{
    dto::{commands::user::UserCreationData, requests::user::UserCreationRequest},
    entities::{
        identifiers::{Identifier, UserID},
        user::User,
    },
};

use std::marker::PhantomData;

pub struct UserMother<ID: Identifier> {
    id: PhantomData<ID>,
}

impl<ID: Identifier> UserMother<ID> {
    pub fn random_example(id: ID) -> User<ID> {
        User::generate(id)
    }
    pub fn creation_request(id: ID) -> UserCreationRequest {
        UserCreationRequest::new(
            Some("John".to_owned()),
            Some("Smith".to_owned()),
            Some(format!("abc{:#?}@efg.com", id)),
            Some("+7 123-456-7890".to_owned()),
            "@tg_username".to_owned(),
            None,
        )
    }
    pub fn creation_data(id: ID) -> UserCreationData<ID> {
        let request = Self::creation_request(id);
        UserCreationData::from_request(request).unwrap()
    }
    pub fn entity(id: ID) -> User<ID> {
        let creation_data = Self::creation_data(id.clone());
        User::new(UserID::new(id), creation_data)
    }
}
