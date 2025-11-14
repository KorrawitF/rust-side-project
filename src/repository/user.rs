use std::{sync::Arc};

use migration::async_trait::async_trait;
use sea_orm::{ActiveModelTrait, DbErr};

use crate::{model::user::{self}, repository::repo_trait::{RepositoryArc, User}};

use sea_orm::DatabaseConnection;

pub struct UserRepository {
    db: DatabaseConnection,
}

impl UserRepository {
    pub fn init_user_repository(db: DatabaseConnection) -> RepositoryArc {
        Arc::new(Self {db})
    }
}

#[async_trait]
impl User for UserRepository{
    async fn create_user(&self, user: user::ActiveModel) -> Result<user::Model, DbErr> {
        let result = match user.insert(&self.db).await{
            Ok(result) => result,
            Err(e) => {
                print!("{}", e);
                return Err(e);
            }
        };
        Ok(result)
    }
}