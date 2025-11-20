use std::{sync::Arc};

use axum::{Router, routing::post};
use migration::{Migrator, MigratorTrait};
use experimental::{config::Config, controller::{user::create_user}, repository::user::UserRepository, service::create_user::UserService, setup::database};

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let config = Config::init().unwrap();
    let addr = format!("{}:{}", config.server.host, config.server.port);
    let db = &database::connect(config).await.unwrap();
    let _ = Migrator::up(db, None).await;

    let user_repository = UserRepository::init_user_repository(db.clone());
    let user_service = UserService::init_user_service(Arc::clone(&user_repository));
    let service = Arc::clone(&user_service);

    let app = Router::new().
        route("/users", post(move |body| create_user(body, service)));
    println!("service is running on -> {:?}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}