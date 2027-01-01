use std::net::TcpListener;
use secrecy::ExposeSecret;
use sqlx::{PgPool};
use ztp_newsletter::startup::run;
use ztp_newsletter::configuration::get_configuration;
use ztp_newsletter::{init_subscriber};
use ztp_newsletter::telemetry::get_subscriber;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let subscriber = get_subscriber("zero2prod".into(), "info".into(), std::io::stdout);
    init_subscriber(subscriber);

    // Panic if we can't read configuration
    let configuration = get_configuration().expect("Failed to read configuration.");
    let connection = PgPool::connect(&configuration.database.connection_string().expose_secret()).await
        .expect("Failed to connect to Postgres.");
    // We have removed the hard-coded `8000` - it's now coming from our settings!
    let address = format!("127.0.0.1:{}", configuration.application_port);
    let listener = TcpListener::bind(address)?;
    run(listener, connection)?.await
}

