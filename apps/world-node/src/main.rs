use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct Health {
    status: &'static str,
    stage: &'static str,
    protocol_version: u16,
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        stage: "foundation",
        protocol_version: forest_protocol::PROTOCOL_VERSION,
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let app = Router::new().route("/health", get(health));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:4200").await?;
    tracing::info!(address = %listener.local_addr()?, "Forest foundation node; health endpoint only");

    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            if let Err(error) = tokio::signal::ctrl_c().await {
                tracing::error!(%error, "Failed to listen for shutdown signal");
            }
        })
        .await?;
    Ok(())
}
