import pytest


VALID_TOML = (
    "[retention]\n"
    "keep_last = 10\n"
    "keep_daily = 7\n"
    "keep_weekly = 4\n"
    "keep_monthly = 12\n"
    "keep_yearly = 3\n"
    "\n"
    "[storage]\n"
    'screenshot_path = "/tmp/screens"\n'
    'log_path = "/tmp/logs"\n'
)


@pytest.fixture
def reset_singleton():
    import screenlogs.config as cfg

    cfg.Config._instance = None
    yield


@pytest.fixture
def tmp_config_path(tmp_path, monkeypatch):
    import screenlogs.config as cfg

    config_dir = tmp_path / "screenlogs"
    config_dir.mkdir()
    config_path = config_dir / "screenlogs.toml"
    config_path.write_text(VALID_TOML)
    monkeypatch.setattr(cfg, "CONFIG_PATH", config_path)
    return config_path


@pytest.fixture
def config(reset_singleton, tmp_config_path):
    from screenlogs.config import Config

    return Config()
