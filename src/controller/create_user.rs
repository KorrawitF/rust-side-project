use std::sync::Arc;

use sea_orm::{ActiveValue::Set, DbErr};

use crate::{model::user::{self}, service::create_user::UserService, utils::hashing};

pub async fn create_user(
    user_service: Arc<UserService>
) -> Result<String, DbErr> {
    let hash_password = hashing::hashing("password".to_string());
    let user = user::ActiveModel{
        name: Set("test".to_owned()),
        email: Set("test@mail.co".to_owned()),
        password: Set(hash_password).to_owned(),
        ..Default::default()
    };

    let service = match user_service.create_user(user).await{
        Ok(user) => user,
        Err(e) => {
            return Err(e);
        }
    };

    Ok(service.email)
}