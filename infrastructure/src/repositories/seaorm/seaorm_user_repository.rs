use crate::repositories::seaorm::entity::users;
use crate::repositories::seaorm::entity::users::ActiveModel as UserActiveModel;
use crate::repositories::seaorm::entity::users::Entity as Users;
use async_trait::async_trait;
use domain::dto::commands::user::UserCreationData;
use domain::dto::requests::user::UserCreationRequest;
use domain::entities::email::Email;
use domain::entities::identifiers::UserID;
use domain::entities::password_hash::PasswordHash;
use domain::entities::phone::Phone;
use domain::entities::tg_account::TgAccount;
use domain::entities::user::UserRole;
use domain::repositories::user_repository::UserRepository;

use sea_orm::prelude::*;
use sea_orm::ActiveValue::Set;
use sea_orm::QueryFilter;
use sea_orm::{DatabaseConnection, EntityTrait};
use std::error::Error;

mod specification {
    use domain::entities::user::User;
    pub type SpecUser = User<i32>;
}

use specification::SpecUser as User;

#[derive(Debug, Clone)]
pub struct SeaormUserRepository {
    db: DatabaseConnection,
}

impl SeaormUserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl UserRepository<i32> for SeaormUserRepository {
    async fn find_by_id(
        &self,
        id: UserID<i32>,
    ) -> Result<Option<User>, Box<dyn Error + Send + Sync>> {
        let find_result: Option<users::Model> =
            Users::find_by_id(*id.inner()).one(&self.db).await?;
        if let Some(db_user) = find_result {
            let request = UserCreationRequest::new(
                db_user.last_name,
                db_user.first_name,
                db_user.email,
                db_user.phone,
                db_user.tg_account,
                db_user.password_hash.clone(),
            );
            let mut data = UserCreationData::from_request(request)?;
            data.password_hash = db_user
                .password_hash
                .map(|ph| PasswordHash::from_hash(ph.as_str()));
            data.password_created = db_user.password_created.map(|dt| dt.to_utc());
            let mut user = User::new(UserID::<i32>::new(db_user.id), data);
            user.set_role(UserRole::from_int(db_user.role_id as usize)?);
            return Ok(Some(user));
        }
        Ok(None)
    }

    async fn find_all(&self) -> Result<Vec<User>, Box<dyn Error + Send + Sync>> {
        let db_users: Vec<users::Model> = Users::find().all(&self.db).await?;
        let mut users = Vec::<User>::new();
        for db_user in db_users {
            let request = UserCreationRequest::new(
                db_user.last_name,
                db_user.first_name,
                db_user.email,
                db_user.phone,
                db_user.tg_account,
                db_user.password_hash.clone(),
            );
            let mut data = UserCreationData::from_request(request)?;
            data.password_hash = db_user
                .password_hash
                .map(|ph| PasswordHash::from_hash(ph.as_str()));
            data.password_created = db_user.password_created.map(|dt| dt.to_utc());
            let user = User::new(UserID::<i32>::new(db_user.id), data);
            users.push(user);
        }
        return Ok(users);
    }

    async fn create(
        &self,
        user_creation_data: UserCreationData<i32>,
    ) -> Result<UserID<i32>, Box<dyn Error + Send + Sync>> {
        let new_user_active_model = UserActiveModel {
            role_id: Set(user_creation_data.role.to_int() as i32),
            first_name: Set(user_creation_data.first_name.map(|e| e.0.clone())),
            last_name: Set(user_creation_data.last_name.map(|e| e.0.clone())),
            email: Set(user_creation_data.email.map(|e| e.0)),
            phone: Set(user_creation_data.phone.map(|p| p.0)),
            tg_account: Set(user_creation_data.tg_account.0),
            password_hash: Set(user_creation_data.password_hash.map(|ph| ph.0)),
            password_created: Set(user_creation_data
                .password_created
                .map(|dt| dt.fixed_offset())),
            ..Default::default()
        };
        // UserActiveModel::new();
        let created_user = new_user_active_model.insert(&self.db).await?;
        Ok(created_user.id.into())
    }

    async fn update<'a>(
        &self,
        user: &'a User,
    ) -> Result<UserID<i32>, Box<dyn Error + Send + Sync>> {
        let updated_user_active_model = UserActiveModel {
            id: Set(*user.get_id().inner()),
            role_id: Set(user.get_role().to_int() as i32),
            first_name: Set(user.get_first_name().map(|e| e.0.clone())),
            last_name: Set(user.get_last_name().map(|e| e.0.clone())),
            email: Set(user.get_email().map(|e| e.0.clone())),
            phone: Set(user.get_phone().map(|p| p.0.clone())),
            tg_account: Set(user.get_tg_account().0.clone()),
            password_hash: Set(user.get_password_hash().map(|ph| ph.0)),
            password_created: Set(user.get_password_created().map(|dt| dt.fixed_offset())),
            ..Default::default()
        };
        let updated_user = updated_user_active_model.update(&self.db).await?;
        Ok(updated_user.id.into())
    }

    async fn delete(
        &self,
        user_id: UserID<i32>,
    ) -> Result<UserID<i32>, Box<dyn Error + Send + Sync>> {
        Users::delete_by_id(*user_id.inner()).exec(&self.db).await?;
        Ok(user_id)
    }

    async fn find_by_phone(
        &self,
        phone: &Phone,
    ) -> Result<Option<User>, Box<dyn Error + Send + Sync>> {
        let find_result = Users::find()
            .filter(users::Column::Phone.eq(&phone.0))
            .one(&self.db)
            .await?;
        if let Some(db_user) = find_result {
            let request = UserCreationRequest::new(
                db_user.last_name,
                db_user.first_name,
                db_user.email,
                db_user.phone,
                db_user.tg_account,
                db_user.password_hash.clone(),
            );
            let mut data = UserCreationData::from_request(request)?;
            data.password_hash = db_user
                .password_hash
                .map(|ph| PasswordHash::from_hash(ph.as_str()));
            data.password_created = db_user.password_created.map(|dt| dt.to_utc());
            let mut user = User::new(UserID::<i32>::new(db_user.id), data);
            user.set_role(UserRole::from_int(db_user.role_id as usize)?);
            return Ok(Some(user));
        }
        Ok(None)
    }

    async fn find_by_email(
        &self,
        email: &Email,
    ) -> Result<Option<User>, Box<dyn Error + Send + Sync>> {
        let find_result = Users::find()
            .filter(users::Column::Email.eq(&email.0))
            .one(&self.db)
            .await?;
        if let Some(db_user) = find_result {
            let request = UserCreationRequest::new(
                db_user.last_name,
                db_user.first_name,
                db_user.email,
                db_user.phone,
                db_user.tg_account,
                db_user.password_hash.clone(),
            );
            let mut data = UserCreationData::from_request(request)?;
            data.password_hash = db_user
                .password_hash
                .map(|ph| PasswordHash::from_hash(ph.as_str()));
            data.password_created = db_user.password_created.map(|dt| dt.to_utc());
            let mut user = User::new(UserID::<i32>::new(db_user.id), data);
            user.set_role(UserRole::from_int(db_user.role_id as usize)?);
            return Ok(Some(user));
        }
        Ok(None)
    }

    async fn find_by_tg_account(
        &self,
        tg_account: &TgAccount,
    ) -> Result<Option<User>, Box<dyn Error + Send + Sync>> {
        let find_result = Users::find()
            .filter(users::Column::TgAccount.eq(&tg_account.0))
            .one(&self.db)
            .await?;
        if let Some(db_user) = find_result {
            let request = UserCreationRequest::new(
                db_user.last_name,
                db_user.first_name,
                db_user.email,
                db_user.phone,
                db_user.tg_account,
                db_user.password_hash.clone(),
            );
            let mut data = UserCreationData::from_request(request)?;
            data.password_hash = db_user
                .password_hash
                .map(|ph| PasswordHash::from_hash(ph.as_str()));
            data.password_created = db_user.password_created.map(|dt| dt.to_utc());
            let mut user = User::new(UserID::<i32>::new(db_user.id), data);
            user.set_role(UserRole::from_int(db_user.role_id as usize)?);
            return Ok(Some(user));
        }
        Ok(None)
    }
}
