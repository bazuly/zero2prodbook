use std::net::TcpListener;

use env_logger::Env;
use rzero::configuration::get_configuration;
use rzero::startup::run;
use sqlx::PgPool;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    let config = get_configuration().expect("Failed to read config.");
    let address = format!("127.0.0.1:{}", config.application_port);
    let connection_pool = PgPool::connect(&config.database.connection_string())
        .await
        .expect("faile to connect to DB");
    let listener = TcpListener::bind(address)?;
    run(listener, connection_pool)?.await
}
