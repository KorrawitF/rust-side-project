use std::{sync::Arc};

use sea_orm::DbErr;

use crate::{model::user, repository::{repo_trait::{RepositoryArc}}};

pub struct UserService {
    repository: RepositoryArc
}

impl UserService {
    pub fn init_user_service(repository: RepositoryArc) -> Arc<Self> {
        Arc::new(Self {repository})
    }

    pub async fn create_user(&self, user: user::ActiveModel) -> Result<user::Model, DbErr> {
        let id = match self.repository.create_user(user).await{
            Ok(id) => id,
            Err(e) => return Err(e)
        };

        Ok(id)
    }
}

