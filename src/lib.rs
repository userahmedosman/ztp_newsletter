pub mod configuration;
pub mod routes;
pub mod startup;
pub mod telemetry;

use actix_web::{HttpRequest, Responder};
use tracing::Subscriber;
use tracing::subscriber::set_global_default;
use tracing_bunyan_formatter::{BunyanFormattingLayer, JsonStorageLayer};
use tracing_log::LogTracer;
use tracing_subscriber::{EnvFilter, Registry};
use tracing_subscriber::layer::SubscriberExt;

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

// pub fn get_subscriber(
//     name: String,
//     env_filter: String
// ) -> impl Subscriber + Send + Sync {
//     let env_filter = EnvFilter::try_from_default_env()
//         .unwrap_or_else(|_| EnvFilter::new(env_filter));
//     let formatting_layer = BunyanFormattingLayer::new(
//         name,
//         std::io::stdout
//     );
//     Registry::default()
//         .with(env_filter)
//         .with(JsonStorageLayer)
//         .with(formatting_layer)
// }

pub fn init_subscriber(subscriber: impl Subscriber + Send + Sync) {
    LogTracer::init().expect("Failed to set logger");
    set_global_default(subscriber).expect("Failed to set subscriber");
}