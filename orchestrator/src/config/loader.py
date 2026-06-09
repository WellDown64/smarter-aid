from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any


@dataclass
class GeneralConfig:
    capture_interval_sec: int = 3
    hud_position: str = "bottom-right"
    language: str = "zh"
    max_suggestions_visible: int = 3
    suggestion_ttl_sec: int = 15


@dataclass
class PrivacyConfig:
    retention_hours: int = 24
    encryption: bool = True
    hotkey_pause: str = "Ctrl+Shift+P"


@dataclass
class LLMConfig:
    provider: str = "qwen"
    model: str = "qwen3.7-plus"
    api_base: str = "https://dashscope.aliyuncs.com/compatible-mode/v1"
    api_key: str = ""


@dataclass
class SceneConfig:
    name: str
    scene_description: str
    prompt: str


@dataclass
class AppConfig:
    general: GeneralConfig = field(default_factory=GeneralConfig)
    privacy: PrivacyConfig = field(default_factory=PrivacyConfig)
    llm: LLMConfig = field(default_factory=LLMConfig)
    scenes: list[SceneConfig] = field(default_factory=list)

    def __post_init__(self) -> None:
        if isinstance(self.general, dict):
            self.general = GeneralConfig(**self.general)
        if isinstance(self.privacy, dict):
            self.privacy = PrivacyConfig(**self.privacy)
        if isinstance(self.llm, dict):
            self.llm = LLMConfig(**self.llm)
        self.scenes = [
            SceneConfig(**s) if isinstance(s, dict) else s
            for s in self.scenes
        ]


def load_config(path: str) -> AppConfig:
    import tomllib

    try:
        with open(path, "rb") as f:
            data = tomllib.load(f)
    except FileNotFoundError:
        raise ConfigError(f"Config file not found: {path}")
    except PermissionError:
        raise ConfigError(f"Permission denied reading config: {path}")
    except tomllib.TOMLDecodeError as e:
        raise ConfigError(f"Invalid TOML in config {path}: {e}")

    general = GeneralConfig(**data.get("general", {}))
    privacy = PrivacyConfig(**data.get("privacy", {}))
    llm = LLMConfig(**data.get("llm", {}))
    llm.api_key = llm.api_key or _env("SMARTERAID_API_KEY", "")
    scenes = [SceneConfig(**s) for s in data.get("scenes", [])]

    return AppConfig(general=general, privacy=privacy, llm=llm, scenes=scenes)


class ConfigError(Exception):
    """Configuration loading error."""
    pass


def _env(name: str, default: str) -> str:
    import os

    return os.environ.get(name, default)
