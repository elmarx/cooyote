use crate::cli::{Args, Commands};
use clap::Parser;
use eros::Context;
use tracing::info;

mod cli;
mod config;
mod daemon;
mod debug;
mod error;
mod http;
mod mqtt;
mod zyaura;

#[tokio::main]
async fn main() -> eros::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let args = Args::parse();

    // Config always has sensible defaults (HTTP enabled, MQTT disabled), even if no
    // config file is found.
    let config = config::get_config_path(args.config)
        .map(config::Config::from_file)
        .transpose()
        .context("Failed to load config")?
        .unwrap_or_default();

    info!(?config, "Loaded configuration");

    let sensor = zyaura::Sensor::new().context("Failed to connect to sensor")?;
    info!("Connected to sensor");

    let stream = sensor.stream();

    match args.command {
        Some(Commands::Debug) => {
            debug::run(stream).await;
        }
        None => daemon::run(stream, config).await.context("daemon")?,
    }

    Ok(())
}
