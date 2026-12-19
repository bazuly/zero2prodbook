use std::net::TcpListener;

use rzero::configuration::get_configuration;
use rzero::startup::run;
use sqlx::{Connection, PgConnection, PgPool};

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let config = get_configuration().expect("Failed to read config.");
    let address = format!("127.0.0.1:{}", config.application_port);
    let connection_pool = PgPool::connect(&config.database.connection_string())
        .await
        .expect("faile to connect to DB");
    let listener = TcpListener::bind(address)?;
    run(listener, connection)?.await
}
