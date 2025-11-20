use std::sync::Arc;

use axum::{Json, http::StatusCode, response::IntoResponse};
use sea_orm::{ActiveValue::Set};
use serde::Deserialize;

use crate::{model::user::{self}, service::create_user::UserService, utils::hashing};

#[derive(Deserialize)]
pub struct  UserReq {
    name: String,
    email: String,
    password: String
}

pub async fn create_user(
    Json(body): Json<UserReq>,
    user_service: Arc<UserService>
) -> impl IntoResponse {
    let hash_password = hashing::hashing(body.password.to_string());
    let user = user::ActiveModel{
        name: Set(body.name.to_owned()),
        email: Set(body.email.to_owned()),
        password: Set(hash_password).to_owned(),
        ..Default::default()
    };

    match user_service.create_user(user).await {
        Ok(user) => (
            StatusCode::CREATED,
            Json(user)
        ).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(e.to_string())
        ).into_response(),
    }
}