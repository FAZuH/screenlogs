"""Configuration loading, storage, and dataclass definitions.

The config module discovers the platform-specific config directory at import
time, then provides a singleton :class:`Config` that reads and writes a TOML
config file.
"""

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
    """Singleton config backed by a TOML file on disk.

    The first instantiation reads the TOML file at :data:`CONFIG_PATH` and
    populates the :attr:`retention` and :attr:`screenshot` attributes.
    Subsequent instantiations return the same object (singleton), though
    ``__init__`` runs each time and re-reads the file.

    Raises:
        FileNotFoundError: If the TOML file does not exist.
        tomllib.TOMLDecodeError: If the file contains invalid TOML.
        KeyError: If a required section (``[retention]`` or ``[screenshot]``)
            is missing.
    """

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
        """Persist the current in-memory config back to the TOML file."""
        with open(self.config_path, mode="wb") as f:
            tomli_w.dump(asdict(self._toml_config), f)


@dataclass
class TomlConfig:
    """Root dataclass mirroring the TOML file structure.

    Attributes:
        retention: Retention policy settings.
        screenshot: Screenshot capture settings.
    """

    retention: "RetentionConfig"
    screenshot: "ScreenshotConfig"


@dataclass
class ScreenshotConfig:
    """Settings for periodic screenshot capture.

    Attributes:
        capture_interval: Seconds between consecutive captures.
        output_dir: Directory path where screenshot files are written.
    """

    capture_interval: int
    output_dir: str


@dataclass
class RetentionConfig:
    """Retention policy controlling which historical screenshots are kept.

    Each attribute defines a count of screenshots to preserve at that
    granularity.  A value of ``0`` means "keep nothing" at that level.

    Attributes:
        keep_last: Number of most recent screenshots to retain.
        keep_daily: Number of daily snapshots to retain.
        keep_weekly: Number of weekly snapshots to retain.
        keep_monthly: Number of monthly snapshots to retain.
        keep_yearly: Number of yearly snapshots to retain.
    """

    keep_last: int
    keep_daily: int
    keep_weekly: int
    keep_monthly: int
    keep_yearly: int
