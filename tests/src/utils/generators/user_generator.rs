use super::FakeEntity;
use domain::dto::commands::user::UserCreationData;
use domain::entities::email::Email;
use domain::entities::identifiers::{Identifier, UserID};
use domain::entities::phone::Phone;
use domain::entities::tg_account::TgAccount;
use domain::entities::user::{FirstName, LastName, User, UserRole};
use fake::faker::internet::raw::{FreeEmail as FakeEmail, Username as FakeUsername};
use fake::faker::name::raw::{FirstName as FakeFirstName, LastName as FakeLastName};
use fake::{locales::EN, Fake};

impl<ID: Identifier> FakeEntity<ID> for User<ID> {
    fn generate(id: ID) -> Self {
        let mut rng = rand::rng();
        use rand::distr::weighted::WeightedIndex;
        use rand_distr::{Distribution, Normal};
        let roles = [UserRole::Default, UserRole::AdAgent, UserRole::Moderator];
        let role_weights = vec![98, 2];

        let dist = WeightedIndex::new(&role_weights).unwrap();
        let mean = 5.5;
        let std_dev = 2.0;
        let normal = Normal::new(mean, std_dev).unwrap();

        let role_id_index = dist.sample(&mut rng);
        let role = roles[role_id_index];
        let raw_first_name: String = FakeFirstName(EN).fake();
        let mut raw_last_name: String = FakeLastName(EN).fake();
        raw_last_name.retain(|c| c != '\'');
        let raw_email: String = FakeEmail(EN).fake();
        let raw_phone = super::generate_phone_number(&mut rng);
        let raw_tg_username: String = {
            let mut username: String;
            loop {
                username = FakeUsername(EN).fake();
                username.retain(|c| c != '.');
                if username.len() >= 5 {
                    break;
                }
            }
            format!("@{}", username)
        };
        let rating = f64::max(0.0, normal.sample(&mut rng)) as u32;
        let creation_data = UserCreationData::new(
            Some(FirstName::new(&raw_first_name).unwrap()),
            Some(LastName::new(&raw_last_name).unwrap()),
            Some(Email::new(&raw_email).unwrap()),
            Some(Phone::new(&raw_phone).unwrap()),
            TgAccount::new(&raw_tg_username).unwrap(),
            None,
            None,
        );
        let mut user = Self::new(UserID::new(id), creation_data);
        user.set_role(role);
        user.set_rating(rating);
        user
    }
}
