use eyre::Result;
use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::daemon::Daemon;

mod config;
mod consts;
mod daemon;
mod utils;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    color_eyre::install()?;
    Config::init()?;

    Daemon::new().run()?;
    Ok(())
}
