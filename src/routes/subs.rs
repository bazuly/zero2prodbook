use actix_web::{HttpResponse, web};
use chrono::Utc;
use log;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(serde::Deserialize)]
pub struct FormData {
    email: String,
    name: String,
}

pub async fn subscribe(form: web::Form<FormData>, db_pool: web::Data<PgPool>) -> HttpResponse {
    log::info!("Saving new subscriber details in the databse");
    match sqlx::query!(
        r#"
        INSERT INTO subscriptions (id, email, name, subscribed_at)
        VALUES ($1, $2, $3, $4)
        "#,
        Uuid::new_v4(),
        form.email,
        form.name,
        Utc::now(),
    )
    .execute(db_pool.get_ref())
    .await
    {
        Ok(_) => {
            log::info!("New subs details have been saved");
            HttpResponse::Ok().finish()
        }

        Err(_) => {
            log::info!("Error while subscribing");
            HttpResponse::InternalServerError().finish()
        }
    }
}
