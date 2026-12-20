use std::net::TcpListener;

use actix_web::middleware::Logger;
use actix_web::{App, HttpServer, dev::Server, web};
use sqlx::PgPool;

use crate::{health_check, routes::subscribe};

pub fn run(listener: TcpListener, db_pool: PgPool) -> Result<Server, std::io::Error> {
    let db_pool = web::Data::new(db_pool);
    let server = HttpServer::new(move || {
        App::new()
            // middlewares are added using the 'wrap' method on 'App'
            .wrap(Logger::default())
            .route("/health_check", web::get().to(health_check))
            .route("/subscribe", web::post().to(subscribe))
            .app_data(db_pool.clone())
    })
    .listen(listener)?
    .run();
    Ok(server)
}
