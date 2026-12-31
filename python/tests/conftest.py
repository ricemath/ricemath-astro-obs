"""Shared pytest plugin configuration for Python tests."""

from _pytest.config import Config


def pytest_configure(config: Config) -> None:
    """Load pytester for the documented examples test."""
    config.pluginmanager.import_plugin("pytester")
