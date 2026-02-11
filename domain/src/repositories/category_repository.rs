use crate::entities::identifiers::{CategoryID, Identifier};

use async_trait::async_trait;
use mockall::automock;
use mockall::predicate::*;
use std::error::Error;

#[derive(Debug)]
pub struct Categories<ID: Identifier> {
    pub inner: Vec<(CategoryID<ID>, String)>,
}

#[automock]
#[async_trait]
pub trait CategoryRepository<ID>: Send + Sync
where
    ID: Identifier,
{
    async fn get_all_categories(&self) -> Result<Categories<ID>, Box<dyn Error + Send + Sync>>;
}
