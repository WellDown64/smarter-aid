import json
from src.ipc.protocol import (
    InputEvent, WindowInfo, CaptureMessage,
    Suggestion, DisplayMessage, PauseMessage, HeartbeatMessage,
    parse_server_message, build_client_message,
)


def test_capture_message_roundtrip():
    msg = CaptureMessage(
        timestamp=123.456,
        screenshot="AAAA",
        events=[
            InputEvent(
                type="key", key="a", modifiers=["ctrl"],
                timestamp=123.0
            )
        ],
        window=WindowInfo(title="VS Code", app_class="code"),
    )
    json_str = msg.model_dump_json()
    assert '"type":"capture"' in json_str
    # Verify flat wire format: no nesting
    parsed = CaptureMessage.model_validate_json(json_str)
    assert parsed.window.title == "VS Code"
    assert parsed.events[0].key == "a"


def test_display_message_roundtrip():
    msg = DisplayMessage(
        suggestions=[
            Suggestion(id="abc", text="Try Ctrl+S", priority=1, level="info")
        ],
    )
    json_str = msg.model_dump_json()
    assert '"type":"display"' in json_str
    parsed = DisplayMessage.model_validate_json(json_str)
    assert parsed.suggestions[0].text == "Try Ctrl+S"


def test_pause_message_roundtrip():
    msg = PauseMessage(paused=True)
    json_str = build_client_message(msg)
    assert '"type":"pause"' in json_str
    # Verify roundtrip
    parsed = PauseMessage.model_validate_json(json_str)
    assert parsed.paused is True


def test_parse_server_message_dispatch():
    capture_json = json.dumps({
        "type": "capture",
        "timestamp": 123.0,
        "screenshot": "fake",
        "events": [],
        "window": {"title": "Test", "app_class": "test"},
    })
    result = parse_server_message(capture_json)
    assert isinstance(result, CaptureMessage)

    hb_json = json.dumps({"type": "heartbeat"})
    result = parse_server_message(hb_json)
    assert isinstance(result, HeartbeatMessage)


def test_invalid_json():
    import pytest
    with pytest.raises(Exception):
        CaptureMessage.model_validate_json("not json")
