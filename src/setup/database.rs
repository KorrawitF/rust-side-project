use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use crate::config::Config;
use std::{sync::Arc, time::Duration};

pub async  fn connect(config: Arc<Config>) -> Result<DatabaseConnection, sea_orm::DbErr> {
    let mut opt = ConnectOptions::new(config.database.connection_string());
    opt.max_connections(100)
        .min_connections(5)
        .max_connections(10)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(8))
        .max_lifetime(Duration::from_secs(8))
        .sqlx_logging(true)
        .sqlx_logging_level(log::LevelFilter::Info);

    let db = Database::connect(opt).await?;
    Ok(db)
}