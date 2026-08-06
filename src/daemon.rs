use std::fs::File;
use std::path::Path;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::thread::sleep;

use chrono::DateTime;
use chrono::Local;
use chrono::NaiveDateTime;
use eyre::Context;
use eyre::OptionExt;
use eyre::Result;
use eyre::eyre;
use regex::Regex;
use screenshots::Screen;
use screenshots::image::ImageBuffer;
use screenshots::image::ImageOutputFormat;
use screenshots::image::RgbaImage;
use screenshots::image::imageops;
use tracing::debug;
use tracing::error;
use tracing::info;
use tracing::instrument;

use crate::config::Config;
use crate::consts::APP_NAME;
use crate::utils::AnyhowToEyreExt;
use crate::utils::ErrorIntoLogExt;
use crate::utils::ErrorLogExt;

const IMGFILE_TIMEFORMAT: &str = "%Y%m%d_%H%M%S";
static IMGFILE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"^{APP_NAME}_(\d{{8}})_(\d{{6}})\.png$")).unwrap());

struct ScreenshotFile {
    time: DateTime<Local>,
    path: PathBuf,
    path_string: String,
}

impl ScreenshotFile {
    pub fn new(time: impl Into<NaiveDateTime>) -> Result<Self> {
        let time = time.into();
        let time = time
            .and_local_timezone(Local)
            .earliest()
            .ok_or_eyre(format!("invalid time {time}"))?;

        let path = Self::dir().join(format!(
            "{APP_NAME}_{}.png",
            time.format(IMGFILE_TIMEFORMAT)
        ));

        let path_string = path.to_string_lossy().to_string();

        Ok(Self {
            time,
            path,
            path_string,
        })
    }

    pub fn now() -> Self {
        Self::new(chrono::Local::now().naive_local()).unwrap()
    }

    pub fn from_file(fp: impl AsRef<Path>) -> Result<Self> {
        let fp = fp.as_ref();
        let filename = fp
            .file_name()
            .ok_or_else(|| eyre!("invalid filename {}", fp.display()))?
            .to_string_lossy()
            .to_string();

        let caps = IMGFILE_RE
            .captures(&filename)
            .ok_or_else(|| eyre!("invalid filename {}", fp.display()))?;

        let time =
            NaiveDateTime::parse_from_str(&format!("{}_{}", &caps[1], &caps[2]), "%Y%m%d_%H%M%S")?;

        Self::new(time)
    }

    pub fn create_file(&self) -> Result<File> {
        debug!("writing screenshot at {}", self.path_string());

        let file = File::create(&self.path)
            .wrap_err(format!("failed creating file at {}", self.path_string()))?;

        Ok(file)
    }

    pub fn read_screenshots() -> Result<Vec<Self>> {
        let dir = Self::dir();
        let mut ret: Vec<_> = std::fs::read_dir(dir)?
            .flatten()
            .map(|entry| entry.path())
            .filter(|p| p.is_file())
            .filter_map(|p| Self::from_file(p).ok())
            .collect();

        ret.sort_by_key(|s| s.time);

        Ok(ret)
    }

    pub fn path_string(&self) -> &str {
        &self.path_string
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    fn dir() -> PathBuf {
        Config::get().app.screenshot.output_dir.clone()
    }
}

pub struct Daemon {}

impl Daemon {
    pub fn new() -> Self {
        Self {}
    }

    pub fn run(&self) -> Result<()> {
        let conf = Config::get();
        let retention = Retention::new();

        loop {
            if let Ok(img) =
                Self::take_screenshot().log_with(|e| format!("failed taking a screenshot: {e}"))
            {
                Self::save_screenshot(img)
                    .log_into_with(|e| format!("failed saving screenshot: {e}"));
            }

            retention
                .run()
                .log_into_with(|e| format!("failed to prune stale screenshots: {e}"));
            sleep(conf.app.screenshot.capture_interval());
        }
    }

    #[instrument]
    fn take_screenshot() -> Result<RgbaImage> {
        debug!("getting all screens");
        let screens = Screen::all()
            .into_eyre()
            .wrap_err("failed getting screens")?;
        debug!("found {} screens", screens.len());

        let captures = Self::capture_screens(screens);

        Ok(Self::combine_captures(captures))
    }

    #[instrument(skip_all)]
    fn capture_screens(screens: Vec<Screen>) -> Vec<RgbaImage> {
        let mut captures = Vec::new();

        for screen in &screens {
            debug!("capturing screen {}", screen.display_info.id);
            let capture = match screen.capture() {
                Ok(c) => c,
                Err(e) => {
                    error!("failed capturing screen {}: {e}", screen.display_info.id);
                    continue;
                }
            };
            debug!("captured screen {}", screen.display_info.id);

            captures.push(capture);
        }

        captures
    }

    #[instrument(skip_all)]
    fn combine_captures(captures: Vec<RgbaImage>) -> RgbaImage {
        let mut tot_w = 0;
        let mut max_h = 0;
        let mut count = 0;

        for capture in &captures {
            tot_w += capture.width();
            max_h = max_h.max(capture.height());
            count += 1;
        }

        debug!("combining {count} captures");
        let mut combined = ImageBuffer::new(tot_w, max_h);
        let mut left: u32 = 0;
        for capture in &captures {
            imageops::overlay(&mut combined, capture, left.into(), 0);
            left += capture.width();
        }
        debug!("combined captures");

        combined
    }

    #[instrument(skip_all)]
    fn save_screenshot(img: RgbaImage) -> Result<()> {
        let ss = ScreenshotFile::now();
        let mut file = ss.create_file()?;
        let path_s = ss.path_string();

        img.write_to(&mut file, ImageOutputFormat::Png)
            .wrap_err(format!("failed writing image to {path_s}"))?;

        info!("saved screenshot to {path_s}");
        Ok(())
    }
}

struct Retention {}

impl Retention {
    pub fn new() -> Self {
        Self {}
    }

    pub fn run(&self) -> Result<()> {
        let conf = Config::get().app.retention;
        for (i, ss) in ScreenshotFile::read_screenshots()?.iter().enumerate() {
            if i > conf.keep_last as usize {
                Self::delete(ss.path()).log_into_with(|e| {
                    format!("failed deleting stale screenshot {}: {e}", ss.path_string())
                });
            }
        }

        Ok(())
    }

    fn delete(path: impl AsRef<Path>) -> Result<()> {
        Ok(std::fs::remove_file(path)?)
    }
}
