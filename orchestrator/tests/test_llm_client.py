import pytest
from unittest.mock import patch, AsyncMock, MagicMock
from src.llm.client import QwenClient, LLMResponse


@pytest.mark.asyncio
async def test_client_formats_correct_request():
    client = QwenClient(
        api_key="sk-test",
        api_base="https://dashscope.aliyuncs.com/compatible-mode/v1",
        model="qwen3.7-plus",
    )

    mock_response = MagicMock()
    mock_response.choices = [
        MagicMock(message=MagicMock(content='{"suggestions":["test"],"is_match":true}'))
    ]

    with patch.object(client.client.chat.completions, "create", new_callable=AsyncMock, return_value=mock_response) as mock_create:
        result = await client.analyze(
            screenshot_b64="fake_image_data",
            prompt="You are a productivity assistant",
            scene_description="编程场景",
        )

    call_args = mock_create.call_args[1]
    assert call_args["model"] == "qwen3.7-plus"
    messages = call_args["messages"]
    assert len(messages) == 1
    content = messages[0]["content"]
    assert any(c["type"] == "image_url" for c in content)
    assert any(c["type"] == "text" for c in content)
    # Verify MIME type is PNG
    image_content = [c for c in content if c["type"] == "image_url"][0]
    assert "image/png" in image_content["image_url"]["url"]


@pytest.mark.asyncio
async def test_client_handles_api_error():
    client = QwenClient(
        api_key="sk-test",
        api_base="https://dashscope.aliyuncs.com/compatible-mode/v1",
        model="qwen3.7-plus",
    )

    with patch.object(client.client.chat.completions, "create", new_callable=AsyncMock, side_effect=Exception("API error")):
        with patch("asyncio.sleep", new_callable=AsyncMock):
            result = await client.analyze("fake", "prompt", "scene")
            assert result.error is not None
            assert "API error" in result.error


def test_client_parses_valid_json_response():
    client = QwenClient(api_key="sk-test", api_base="https://test.com", model="test")
    content = '{"is_match": true, "suggestions": ["Use Ctrl+S", "Try Alt+Tab"], "match_reason": "valid scene"}'
    result = client._parse_response(content)
    assert result.is_match is True
    assert len(result.suggestions) == 2
    assert result.error is None


def test_client_handles_malformed_json():
    client = QwenClient(api_key="sk-test", api_base="https://test.com", model="test")
    result = client._parse_response("not json")
    assert result.error is not None
    assert "JSON" in result.error
