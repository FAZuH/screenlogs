"""Tests for screenlogs.config.

Dataclass tests are pure unit tests (no filesystem).
Config tests are integration tests (filesystem I/O).
"""

from dataclasses import asdict
import tomllib

import pytest

from screenlogs.config import RetentionConfig, ScreenshotConfig, TomlConfig


# ── Dataclass unit tests ──────────────────────────────────────────────


class TestRetentionConfig:
    def test_fields(self):
        rc = RetentionConfig(
            keep_last=10, keep_daily=7, keep_weekly=4, keep_monthly=12, keep_yearly=3
        )

        assert rc.keep_last == 10
        assert rc.keep_daily == 7
        assert rc.keep_weekly == 4
        assert rc.keep_monthly == 12
        assert rc.keep_yearly == 3

    def test_zero_values(self):
        rc = RetentionConfig(
            keep_last=0, keep_daily=0, keep_weekly=0, keep_monthly=0, keep_yearly=0
        )

        assert rc.keep_last == 0


class TestScreenshotConfig:
    def test_fields(self):
        sc = ScreenshotConfig(capture_interval=60, output_dir="/tmp/screens")

        assert sc.capture_interval == 60
        assert sc.output_dir == "/tmp/screens"

    def test_zero_interval(self):
        sc = ScreenshotConfig(capture_interval=0, output_dir="")

        assert sc.capture_interval == 0
        assert sc.output_dir == ""


class TestTomlConfig:
    def test_nests_retention_and_screenshot(self):
        rc = RetentionConfig(
            keep_last=10, keep_daily=7, keep_weekly=4, keep_monthly=12, keep_yearly=3
        )
        sc = ScreenshotConfig(capture_interval=60, output_dir="/tmp/screens")
        tc = TomlConfig(retention=rc, screenshot=sc)

        assert tc.retention is rc
        assert tc.screenshot is sc

    def test_asdict_roundtrip(self):
        rc = RetentionConfig(
            keep_last=10, keep_daily=7, keep_weekly=4, keep_monthly=12, keep_yearly=3
        )
        sc = ScreenshotConfig(capture_interval=60, output_dir="/tmp/screens")
        tc = TomlConfig(retention=rc, screenshot=sc)

        d = asdict(tc)
        restored = TomlConfig(
            retention=RetentionConfig(**d["retention"]),
            screenshot=ScreenshotConfig(**d["screenshot"]),
        )

        assert restored.retention.keep_last == 10
        assert restored.screenshot.capture_interval == 60


# ── Config integration tests (filesystem) ────────────────────────────


class TestConfigLoad:
    def test_loads_retention_and_screenshot(self, config):
        assert config.retention.keep_daily == 7
        assert config.retention.keep_weekly == 4
        assert config.screenshot.capture_interval == 60
        assert config.screenshot.output_dir == "/tmp/screens"

    def test_platform_and_paths_are_set(self, config):
        assert config.platform is not None
        assert config.config_dir is not None
        assert config.config_path is not None

    def test_singleton_returns_same_instance(self, config):
        from screenlogs.config import Config

        second = Config()

        assert second is config
        assert id(second) == id(config)

    def test_missing_file_raises_filenotfound(self, reset_singleton, tmp_config_path, monkeypatch):
        import screenlogs.config as cfg

        bogus = tmp_config_path.parent / "nope.toml"
        monkeypatch.setattr(cfg, "CONFIG_PATH", bogus)

        with pytest.raises(FileNotFoundError):
            cfg.Config()

    def test_malformed_toml_raises_decode_error(
        self, reset_singleton, tmp_config_path, monkeypatch
    ):
        import screenlogs.config as cfg

        tmp_config_path.write_text("[[[invalid")
        monkeypatch.setattr(cfg, "CONFIG_PATH", tmp_config_path)

        with pytest.raises(tomllib.TOMLDecodeError):
            cfg.Config()

    def test_missing_retention_section_raises_keyerror(
        self, reset_singleton, tmp_config_path, monkeypatch
    ):
        import screenlogs.config as cfg

        tmp_config_path.write_text('[screenshot]\ncapture_interval = 60\noutput_dir = "/x"\n')
        monkeypatch.setattr(cfg, "CONFIG_PATH", tmp_config_path)

        with pytest.raises(KeyError, match="retention"):
            cfg.Config()

    def test_missing_screenshot_section_raises_keyerror(
        self, reset_singleton, tmp_config_path, monkeypatch
    ):
        import screenlogs.config as cfg

        tmp_config_path.write_text(
            "[retention]\n"
            "keep_last = 10\n"
            "keep_daily = 7\n"
            "keep_weekly = 4\n"
            "keep_monthly = 12\n"
            "keep_yearly = 3\n"
        )
        monkeypatch.setattr(cfg, "CONFIG_PATH", tmp_config_path)

        with pytest.raises(KeyError, match="screenshot"):
            cfg.Config()


class TestConfigWrite:
    def test_write_persists_to_disk(self, config, tmp_config_path):
        config._toml_config.retention.keep_last = 99
        config._toml_config.screenshot.capture_interval = 300

        config.write()

        raw = tmp_config_path.read_text()
        assert "keep_last = 99" in raw
        assert "capture_interval = 300" in raw

    def test_write_roundtrip_through_config(self, reset_singleton, tmp_config_path):
        import screenlogs.config as cfg

        first = cfg.Config()
        first._toml_config.retention.keep_daily = 42
        first._toml_config.screenshot.output_dir = "/custom/screens"
        first.write()

        cfg.Config._instance = None
        second = cfg.Config()

        assert second.retention.keep_daily == 42
        assert second.screenshot.output_dir == "/custom/screens"
