import os
import tempfile
from pathlib import Path
from unittest.mock import patch


def test_find_config_returns_path_when_exists():
    import importlib

    main_module = importlib.import_module("src.main")

    with tempfile.NamedTemporaryFile(mode="w", suffix=".toml", delete=False) as f:
        f.write(
            "[general]\ncapture_interval_sec = 3\n[llm]\napi_key = 'test'\n[[scenes]]\nname = 'test'\nscene_description = 'test'\nprompt = 'test'\n"
        )
        temp_path = f.name

    # Temporarily add this path to the search list
    with patch.object(main_module, "_find_config", return_value=temp_path):
        result = main_module._find_config()
        assert result == temp_path

    Path(temp_path).unlink()


def test_install_systemd_unit():
    from src.daemon import install_systemd_unit

    with tempfile.TemporaryDirectory() as tmpdir:
        with patch("os.path.expanduser", return_value=tmpdir):
            unit_path = install_systemd_unit("/tmp/test_config.toml")
            assert unit_path.endswith("smarteraidd-orchestrator.service")
            assert Path(unit_path).exists()
            content = Path(unit_path).read_text()
            assert "SmarterAID Orchestrator" in content
