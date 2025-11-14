use std::sync::Arc;

use crate::model::user;
use migration::async_trait::async_trait;
use sea_orm::DbErr;

pub type RepositoryArc = Arc<dyn User + Send + Sync>;

#[async_trait]
pub trait User {
    async fn create_user(&self, user: user::ActiveModel) -> Result<user::Model, DbErr>;
}