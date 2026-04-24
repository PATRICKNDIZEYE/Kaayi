mod app;
mod state;

use anyhow::Context;
use qaai_config::Settings;
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::{app::build_router, state::AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let settings = Settings::from_env()?;
    init_tracing(&settings)?;

    let bind_address = settings.api.bind_address();
    let listener = TcpListener::bind(bind_address)
        .await
        .with_context(|| format!("failed to bind api listener on {bind_address}"))?;

    let app_state = AppState::new(settings.clone());
    let app = build_router(app_state);

    info!(address = %bind_address, environment = %settings.environment, "qaai api listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("qaai api server exited unexpectedly")
}

fn init_tracing(settings: &Settings) -> anyhow::Result<()> {
    let env_filter = EnvFilter::try_new(&settings.log_filter)
        .with_context(|| format!("invalid RUST_LOG filter: {}", settings.log_filter))?;

    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(false)
        .compact()
        .finish();

    tracing::subscriber::set_global_default(subscriber)
        .context("failed to install global tracing subscriber")
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};

        let mut stream =
            signal(SignalKind::terminate()).expect("failed to install SIGTERM handler");
        stream.recv().await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("shutdown signal received");
}
