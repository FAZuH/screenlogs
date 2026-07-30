import os
from pathlib import Path
import tomllib
from dataclasses import dataclass, asdict
import tomli_w

from screenlogs.platform import Platform

PLATFORM = Platform.get()
match PLATFORM:
    case Platform.WINDOWS:
        CONFIG_DIR = Path(os.path.expandvars("%APPDATA%/screenlogs"))
    case Platform.LINUX | Platform.MACOS:
        CONFIG_DIR = Path(os.path.expandvars("$XDG_CONFIG_HOME/screenlogs"))

CONFIG_PATH = CONFIG_DIR.joinpath("screenlogs.toml")


class Config:
    _instance = None

    def __new__(cls, *args, **kwargs):
        if cls._instance is None:
            cls._instance = super().__new__(cls)
        return cls._instance

    def __init__(self) -> None:
        self.platform = PLATFORM
        self.config_dir = CONFIG_DIR
        self.config_path = CONFIG_PATH

        with open(self.config_path, mode="rb") as f:
            conf = tomllib.load(f)
            self._toml_config = TomlConfig(
                retention=RetentionConfig(**conf["retention"]),
                screenshot=ScreenshotConfig(**conf["screenshot"]),
            )

        self.retention = self._toml_config.retention
        self.screenshot = self._toml_config.screenshot

    def write(self) -> None:
        with open(self.config_path, mode="wb") as f:
            tomli_w.dump(asdict(self._toml_config), f)


@dataclass
class TomlConfig:
    retention: "RetentionConfig"
    screenshot: "ScreenshotConfig"


@dataclass
class ScreenshotConfig:
    capture_interval: int
    output_dir: str


@dataclass
class RetentionConfig:
    keep_last: int
    keep_daily: int
    keep_weekly: int
    keep_monthly: int
    keep_yearly: int
