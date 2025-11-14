use std::env;
use std::fmt::Error;
use std::sync::Arc;
use dotenv::dotenv;

#[derive(Debug, Clone)]
pub struct Server {
    pub host: String,
    pub port: String
}

#[derive(Debug, Clone)]
pub struct Database {
    pub host: String,
    pub port: String,
    pub username: String,
    pub password: String,
    pub db: String
}

#[derive(Debug, Clone)]
pub struct Config {
    pub server: Server,
    pub database: Database
}

impl Config {
    pub fn init() -> Result<Arc<Config>, Error> {
        dotenv().ok();

        let server_host = env::var("SERVER_PORT").expect("Env Server port not set.");
        let server_port = env::var("SERVER_HOST").expect("Env Server host not set.");
        let db_host = env::var("DB_HOST").expect("Env database host not set.");
        let db_port = env::var("DB_PORT").expect("Env database port not set.");
        let db_username = env::var("DB_USERNAME").expect("Env database username not set.");
        let db_password = env::var("DB_PASSWORD").expect("Env database password not set.");
        let db_name = env::var("DB_NAME").expect("Env database name not set.");

        Ok(Arc::new(Self {
            server: Server {
                port: server_host,
                host: server_port
            },
            database: Database {
                host: db_host,
                port: db_port,
                username: db_username,
                password: db_password,
                db: db_name
            },
        }))
    }
}

impl Database {
    pub fn connection_string(&self) -> String {
        format!("mysql://{}:{}@{}:{}/{}",
            self.username,
            self.password,
            self.host,
            self.port,
            self.db
        )
    }
}