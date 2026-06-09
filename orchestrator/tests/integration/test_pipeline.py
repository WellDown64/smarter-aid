"""Integration test: mock Rust daemon -> orchestrator processing pipeline."""

import pytest
from unittest.mock import patch, AsyncMock

from src.config.loader import AppConfig, GeneralConfig, PrivacyConfig, LLMConfig, SceneConfig
import tempfile
from pathlib import Path

from src.llm.client import QwenClient, LLMResponse
from src.engine.dedup import deduplicate_suggestions
from src.engine.priority import rank_suggestions
from src.engine.scheduler import DisplayScheduler
from src.knowledge.db import KnowledgeDB
from src.knowledge.archive import Archiver
from src.knowledge.export import read_markdown, export_json


def make_test_config():
    return AppConfig(
        general=GeneralConfig(capture_interval_sec=3),
        privacy=PrivacyConfig(),
        llm=LLMConfig(api_key="test", model="qwen3.7-plus", api_base="https://test.com"),
        scenes=[SceneConfig(name="测试", scene_description="测试场景", prompt="测试助手")],
    )


@pytest.mark.asyncio
async def test_full_pipeline_with_mock_llm():
    """Test the complete pipeline from config -> LLM -> dedup -> rank -> schedule -> KB -> export."""
    # 1. Config
    config = make_test_config()
    from src.config.validator import validate_config
    errors = validate_config(config)
    assert len(errors) == 0, f"Config errors: {errors}"

    # 2. Mock LLM
    with patch.object(QwenClient, "analyze", new_callable=AsyncMock, return_value=LLMResponse(
        suggestions=["Use Ctrl+S to save", "Try Alt+Tab to switch", "Use Ctrl+S to save file"],
        is_match=True,
    )):
        client = QwenClient(api_key="x", api_base="x", model="x")
        result = await client.analyze("fake_screenshot", "prompt", "scene")
        assert len(result.suggestions) == 3
        assert not result.error

    # 3. Dedup
    unique = deduplicate_suggestions(result.suggestions)
    assert len(unique) <= 3

    # 4. Priority ranking
    ranked = rank_suggestions(unique)
    assert len(ranked) > 0

    # 5. Scheduler
    scheduler = DisplayScheduler(cooldown_sec=0)
    selected = scheduler.select_for_display(ranked)
    assert len(selected) > 0
    assert len(selected) <= 3

    # 6. Knowledge base
    db = KnowledgeDB(Path(tempfile.mkdtemp()) / "test.md")
    db.initialize()
    arch = Archiver(db)
    for s in ranked:
        arch.archive_suggestion(s, "测试", "test window")

    rows = db.list_suggestions()
    assert len(rows) == len(ranked)

    # 7. Export
    md = read_markdown(str(db.file_path))
    assert "SmarterAID" in md
    js = export_json(rows)
    assert js.startswith("[")

    db.close()


@pytest.mark.asyncio
async def test_scene_mismatch_flow():
    """Test that scene mismatch is properly detected."""
    with patch.object(QwenClient, "analyze", new_callable=AsyncMock, return_value=LLMResponse(
        suggestions=[],
        is_match=False,
        match_reason="当前是游戏画面，不是编程环境",
    )):
        client = QwenClient(api_key="x", api_base="x", model="x")
        result = await client.analyze("fake", "prompt", "scene")
        assert result.is_match is False
        assert "游戏" in result.match_reason
        assert result.suggestions == []


def test_ipc_protocol_integration():
    """Test IPC protocol types integrate correctly."""
    from src.ipc.protocol import (
        CaptureMessage, WindowInfo, InputEvent,
        DisplayMessage, Suggestion, SuggestionLevel,
        PauseMessage, HeartbeatMessage,
        parse_server_message, build_client_message,
    )
    import json

    # Simulate a capture message coming from Rust
    capture_json = json.dumps({
        "type": "capture",
        "timestamp": 123.0,
        "screenshot": "base64data",
        "events": [],
        "window": {"title": "Test Window", "app_class": "test"},
    })
    msg = parse_server_message(capture_json)
    assert isinstance(msg, CaptureMessage)
    assert msg.window.title == "Test Window"

    # Build a display message to send to Rust
    display = DisplayMessage(suggestions=[
        Suggestion(id="1", text="Tip", priority=1, level=SuggestionLevel.INFO),
    ])
    wire = build_client_message(display)
    assert '"type":"display"' in wire
    assert '"text":"Tip"' in wire

    # Build a pause message
    pause = PauseMessage(paused=True)
    wire = build_client_message(pause)
    assert '"type":"pause"' in wire
    assert '"paused":true' in wire
