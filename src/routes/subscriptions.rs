use actix_web::{web, HttpResponse};
use crate::FormData;

pub async fn subscribe(form: web::Form<FormData>) -> HttpResponse {
    HttpResponse::Ok().finish()
}