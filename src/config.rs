use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use eyre::Context;
use eyre::ContextCompat;
use eyre::Result;
use serde::Deserialize;
use serde::Serialize;

use crate::consts::APP_NAME;

static CONF_INSTANCE: OnceLock<Config> = OnceLock::new();
const CONF_FILENAME: &str = concat!(env!("CARGO_PKG_NAME"), ".toml");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub conf_path: PathBuf,
    pub app: AppConfig,
}

impl Config {
    /// Get the runtime config.
    ///
    /// # Panics
    ///
    /// Panics if [`Self::init`] has not been called.
    pub fn get() -> &'static Self {
        CONF_INSTANCE.get().unwrap()
    }

    /// Load the config, and save it to the singleton variable.
    ///
    /// # Panics
    ///
    /// Panics if the config was already initialized.
    ///
    /// # Errors
    ///
    /// This function will return an error if
    /// 1. Failed getting the config directory,
    /// 2. Failed opening the config file,
    /// 3. [`ScreenshotConfig::output_dir`] is not a directory, or
    /// 4. Failed creating the screenshot output directory.
    pub fn init() -> Result<()> {
        let conf_dir = dirs::config_dir().wrap_err("failed to get config directory")?;
        let conf_path = conf_dir.join(CONF_FILENAME);

        let app_conf = if conf_path.exists() {
            let configs = fs::read_to_string(&conf_dir)
                .wrap_err_with(|| format!("failed to open {}", conf_dir.to_string_lossy()))?;
            toml::from_str(&configs)?
        } else {
            AppConfig::default()
        };

        let output_dir = &app_conf.screenshot.output_dir;
        if !output_dir.exists() {
            fs::create_dir_all(output_dir).wrap_err_with(|| {
                format!(
                    "failed creating screenshot.output_dir: {}",
                    output_dir.to_string_lossy()
                )
            })?;
        }

        let conf = Self {
            conf_path,
            app: app_conf,
        };
        CONF_INSTANCE.set(conf).unwrap();
        Ok(())
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    pub screenshot: ScreenshotConfig,
    pub retention: RetentionConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScreenshotConfig {
    /// Interval of screen capture in seconds.
    pub capture_interval_sec: u32,
    /// Output directory of captured screenshots.
    pub output_dir: PathBuf,
}

impl ScreenshotConfig {
    pub fn capture_interval(&self) -> Duration {
        Duration::from_secs(self.capture_interval_sec.into())
    }
}

impl Default for ScreenshotConfig {
    fn default() -> Self {
        Self {
            capture_interval_sec: 10,
            output_dir: dirs::picture_dir()
                .wrap_err("failed to get picture directory")
                .unwrap()
                .join(APP_NAME),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RetentionConfig {
    pub keep_last: u32,
    pub keep_daily: u32,
    pub keep_weekly: u32,
    pub keep_monthly: u32,
    pub keep_yearly: u32,
}

impl Default for RetentionConfig {
    fn default() -> Self {
        Self {
            keep_last: 180,
            keep_daily: 0,
            keep_weekly: 0,
            keep_monthly: 0,
            keep_yearly: 0,
        }
    }
}
