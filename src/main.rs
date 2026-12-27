use std::net::TcpListener;
use env_logger::Env;
use sqlx::{PgPool};
use ztp_newsletter::startup::run;
use ztp_newsletter::configuration::get_configuration;
#[tokio::main]
async fn main() -> std::io::Result<()> {
    //init logger
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    // Panic if we can't read configuration
    let configuration = get_configuration().expect("Failed to read configuration.");
    let connection = PgPool::connect(&configuration.database.connection_string()).await
        .expect("Failed to connect to Postgres.");
    // We have removed the hard-coded `8000` - it's now coming from our settings!
    let address = format!("127.0.0.1:{}", configuration.application_port);
    let listener = TcpListener::bind(address)?;
    run(listener, connection)?.await
}