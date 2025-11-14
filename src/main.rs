use std::sync::Arc;

use migration::{Migrator, MigratorTrait};
use experimental::{config::Config, controller::{create_user}, repository::{database, user::UserRepository}, service::create_user::UserService};

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let config = Config::init().unwrap();
    let db = &database::connect(config).await.unwrap();
    let _ = Migrator::up(db, None).await;

    let user_repository = UserRepository::init_user_repository(db.clone());
    let user_service = UserService::init_user_service(Arc::clone(&user_repository));
    let service = Arc::clone(&user_service);
    let _ = create_user::create_user(service).await;
}