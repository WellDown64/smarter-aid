from __future__ import annotations

import logging

from src.config.loader import SceneConfig
from src.llm.client import QwenClient, LLMResponse

logger = logging.getLogger(__name__)


class SceneDetector:
    def __init__(self, client: QwenClient):
        self.client = client

    def detect(
        self,
        screenshot_b64: str,
        active_scene: SceneConfig,
    ) -> LLMResponse:
        return self.client.analyze(
            screenshot_b64=screenshot_b64,
            prompt=active_scene.prompt,
            scene_description=active_scene.scene_description,
        )

    def find_matching_scene(
        self,
        screenshot_b64: str,
        scenes: list[SceneConfig],
        current_scene: SceneConfig | None,
    ) -> tuple[SceneConfig, LLMResponse]:
        # If user has selected a scene, check if it matches
        if current_scene:
            response = self.detect(screenshot_b64, current_scene)
            if response.is_match:
                return current_scene, response
            logger.info(f"Scene mismatch: {response.match_reason}")
            return current_scene, response

        # Fallback: use the first configured scene
        fallback = scenes[0] if scenes else SceneConfig(
            name="通用", scene_description="通用场景", prompt="通用助手"
        )
        response = self.detect(screenshot_b64, fallback)
        return fallback, response
