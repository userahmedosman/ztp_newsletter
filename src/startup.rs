use std::net::TcpListener;
use actix_web::dev::Server;
use actix_web::{web, App, HttpServer};
use sqlx::{PgConnection, PgPool};
use actix_web::middleware::Logger;
use crate::{greet, routes};

pub fn run(listener: TcpListener, connection:PgPool) -> Result<Server, std::io::Error> {
    let connection = web::Data::new(connection);
    let server = HttpServer::new(move ||{ App::new()
        .wrap(Logger::default())
        .route("/", web::get().to(greet))
        .route("/health_check", web::get().to(routes::health_check))
        .route("/subscriptions", web::post().to(routes::subscribe))
        .app_data(connection.clone())})
        .listen(listener)?
        .run();

    Ok(server)
}