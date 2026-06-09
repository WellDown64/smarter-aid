import pytest
from unittest.mock import MagicMock, AsyncMock
from src.scene.detector import SceneDetector
from src.llm.client import LLMResponse
from src.config.loader import SceneConfig


@pytest.mark.asyncio
async def test_detector_calls_llm_with_correct_params():
    mock_client = MagicMock()
    mock_client.analyze = AsyncMock(return_value=LLMResponse(
        suggestions=["Use Ctrl+S"],
        is_match=True,
        match_reason="Looks like coding",
    ))

    detector = SceneDetector(mock_client)
    scene = SceneConfig(
        name="编程",
        scene_description="编程开发环境",
        prompt="你是一个编程效率助手",
    )

    result = await detector.detect(screenshot_b64="fake_screenshot", active_scene=scene)

    mock_client.analyze.assert_called_once_with(
        screenshot_b64="fake_screenshot",
        prompt="你是一个编程效率助手",
        scene_description="编程开发环境",
    )
    assert result.is_match is True
    assert "Use Ctrl+S" in result.suggestions


@pytest.mark.asyncio
async def test_detector_returns_mismatch():
    mock_client = MagicMock()
    mock_client.analyze = AsyncMock(return_value=LLMResponse(
        suggestions=[],
        is_match=False,
        match_reason="当前屏幕显示的是游戏，不是编程环境",
    ))

    detector = SceneDetector(mock_client)
    scene = SceneConfig(
        name="编程",
        scene_description="编程开发环境",
        prompt="编程助手",
    )

    result = await detector.detect(screenshot_b64="fake", active_scene=scene)
    assert result.is_match is False
    assert "游戏" in result.match_reason


@pytest.mark.asyncio
async def test_find_matching_scene_returns_current_when_match():
    mock_client = MagicMock()
    mock_client.analyze = AsyncMock(return_value=LLMResponse(
        suggestions=["Tip"],
        is_match=True,
        match_reason="matches",
    ))

    detector = SceneDetector(mock_client)
    scenes = [
        SceneConfig(name="编程", scene_description="编程", prompt="p1"),
        SceneConfig(name="通用", scene_description="通用", prompt="p2"),
    ]
    current = scenes[0]

    matched_scene, response = await detector.find_matching_scene(
        screenshot_b64="fake", scenes=scenes, current_scene=current
    )
    assert matched_scene.name == "编程"
    assert response.is_match is True
