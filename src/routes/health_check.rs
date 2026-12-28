use actix_web::{HttpRequest, HttpResponse, Responder};

pub async fn health_check(_req: HttpRequest) -> impl Responder {
    log::info!("Health check successful");
    HttpResponse::Ok()
}