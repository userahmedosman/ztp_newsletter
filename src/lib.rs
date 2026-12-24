pub mod configrations;
pub mod routes;
pub mod startup;

use actix_web::{web, App, HttpRequest, HttpServer, Responder, HttpResponse};
use actix_web::dev::Server;
use std::net::TcpListener;


#[derive(serde::Deserialize)]
struct FormData{
    email: String,
    name: String,
}

async fn greet(req: HttpRequest)-> impl Responder {
    let name = req
        .match_info()
        .get("name")
        .unwrap_or("World");

    format!("Hello{}!", &name)
}
