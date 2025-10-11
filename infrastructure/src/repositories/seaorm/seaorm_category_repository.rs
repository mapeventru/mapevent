use crate::repositories::seaorm::entity::categories;
use crate::repositories::seaorm::entity::categories::Entity as Category;
use async_trait::async_trait;
use domain::repositories::category_repository::{Categories, CategoryRepository};
use sea_orm::prelude::*;
use sea_orm::{DatabaseConnection, EntityTrait};
use std::error::Error;

#[derive(Debug, Clone)]
pub struct SeaormCategoryRepository {
    db: DatabaseConnection,
}

impl SeaormCategoryRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl CategoryRepository<i32> for SeaormCategoryRepository {
    async fn get_all_categories(&self) -> Result<Categories<i32>, Box<dyn Error + Send + Sync>> {
        let found_categories: Vec<categories::Model> = Category::find().all(&self.db).await?;
        let res = found_categories
            .iter()
            .map(|c| (c.id.into(), c.name.clone()))
            .collect();
        Ok(Categories { inner: res })
    }
}
