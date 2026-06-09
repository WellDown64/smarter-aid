from __future__ import annotations

from .loader import AppConfig


def validate_config(config: AppConfig) -> list[str]:
    errors: list[str] = []

    if not config.llm.api_key:
        errors.append(
            "llm.api_key is required (set in config or SMARTERAID_API_KEY env var)"
        )

    if config.general.capture_interval_sec < 1:
        errors.append("capture_interval_sec must be >= 1")

    if config.general.capture_interval_sec > 300:
        errors.append("capture_interval_sec must be <= 300")

    if not config.scenes:
        errors.append("At least one [[scenes]] entry is required")

    for i, scene in enumerate(config.scenes):
        if not scene.prompt:
            errors.append(f"scenes[{i}].prompt is required")
        if not scene.scene_description:
            errors.append(f"scenes[{i}].scene_description is required")

    return errors
