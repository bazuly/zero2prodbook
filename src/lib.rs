pub mod configuration;
pub mod routes;
pub mod startup;

use actix_web::{App, HttpResponse, HttpServer, dev::Server, web};
use std::net::TcpListener;

async fn health_check() -> HttpResponse {
    HttpResponse::Ok().finish()
}

#[cfg(test)]
mod tests {
    use crate::health_check;

    #[tokio::test]
    async fn health_check_success() {
        let response = health_check().await;
        assert!(response.status().is_success())
    }
}
