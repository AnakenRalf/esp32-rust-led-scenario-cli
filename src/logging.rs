use tracing_subscriber::prelude::*;
use tracing_subscriber::{fmt, EnvFilter};

use tracing_appender::non_blocking;
use tracing_appender::non_blocking::WorkerGuard;

use std::fs;
use std::path::Path;

pub fn init() -> anyhow::Result<WorkerGuard> {
    let log_dir = Path::new("logs");
if !log_dir.exists() {
    fs::create_dir_all(log_dir)?;
}

    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("logs/LED_controller.log")?;

    let (non_blocking, guard) = non_blocking(file);

    let fmt_layer = fmt::layer()
        .with_target(false)
        .with_thread_ids(false)
        .with_thread_names(false);

    let file_layer = fmt::layer()
        .with_target(false)
        .with_writer(non_blocking);

    let env = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::registry()
        .with(env)
        .with(fmt_layer)
        .with(file_layer)
        .try_init()
        .ok();

    Ok(guard)
}