import tempfile
from pathlib import Path
from src.config.loader import load_config, AppConfig
from src.config.validator import validate_config


def test_load_minimal_config():
    toml_content = """
[general]
capture_interval_sec = 3

[llm]
model = "qwen3.7-plus"
api_base = "https://dashscope.aliyuncs.com/compatible-mode/v1"
api_key = "test-key"

[[scenes]]
name = "通用"
scene_description = "通用桌面场景"
prompt = "你是一个通用效率助手..."
"""
    with tempfile.NamedTemporaryFile(mode="w", suffix=".toml", delete=False) as f:
        f.write(toml_content)
        path = f.name

    config = load_config(path)
    assert config.general.capture_interval_sec == 3
    assert config.llm.model == "qwen3.7-plus"
    assert len(config.scenes) == 1
    assert config.scenes[0].name == "通用"

    Path(path).unlink()


def test_validate_rejects_missing_llm_api_key():
    config = AppConfig(
        general={"capture_interval_sec": 3},
        privacy={},
        llm={"model": "qwen", "api_base": "https://example.com"},
        scenes=[],
    )
    errors = validate_config(config)
    assert any("api_key" in e.lower() for e in errors)


def test_validate_rejects_no_scenes():
    config = AppConfig(
        general={"capture_interval_sec": 3},
        privacy={},
        llm={"model": "qwen", "api_base": "https://example.com", "api_key": "sk-123"},
        scenes=[],
    )
    errors = validate_config(config)
    assert any("scene" in e.lower() for e in errors)
