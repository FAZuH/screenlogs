use std::fs::File;
use std::thread::sleep;

use eyre::Context;
use eyre::Result;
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

const IMGFILE_TIMEFORMAT: &str = "%Y%m%d_%H%M%S";

pub struct Daemon {}

impl Daemon {
    pub fn new() -> Self {
        Self {}
    }

    pub fn run(&self) -> Result<()> {
        let conf = Config::get();

        loop {
            match Self::take_screenshot() {
                Ok(img) => {
                    if let Err(e) = Self::save_screenshot(img) {
                        error!("failed saving screenshot: {e}");
                    };
                }
                Err(e) => {
                    error!("failed taking a screenshot: {e}");
                }
            }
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
                Err(_) => {
                    error!("failed capturing screen {}", screen.display_info.id);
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
        let out_dir = &Config::get().app.screenshot.output_dir;
        let now = chrono::Local::now().format(IMGFILE_TIMEFORMAT).to_string();

        let out_path = out_dir.join(format!("{APP_NAME}_{now}.png"));
        let out_path_s = out_path.to_string_lossy();
        let mut file =
            File::create(&out_path).wrap_err(format!("failed creating file at {out_path_s}"))?;

        debug!("writing screenshot at {out_path_s}");
        img.write_to(&mut file, ImageOutputFormat::Png)
            .wrap_err(format!("failed writing image to {out_path_s}"))?;

        info!("saved screenshot to {out_path_s}");

        Ok(())
    }
}
