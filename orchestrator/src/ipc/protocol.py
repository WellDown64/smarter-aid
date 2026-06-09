from __future__ import annotations

import json
from enum import Enum
from typing import Optional, Union

from pydantic import BaseModel, Field


class InputEventType(str, Enum):
    KEY = "key"
    MOUSE_MOVE = "mouse_move"
    MOUSE_CLICK = "mouse_click"
    MOUSE_SCROLL = "mouse_scroll"


class InputEvent(BaseModel):
    type: InputEventType
    key: Optional[str] = None
    modifiers: list[str] = Field(default_factory=list)
    x: Optional[int] = None
    y: Optional[int] = None
    button: Optional[str] = None
    dx: Optional[int] = None
    dy: Optional[int] = None
    timestamp: float


class WindowInfo(BaseModel):
    title: str
    app_class: str


class CaptureMessage(BaseModel):
    """Rust -> Python: screenshot + input events."""
    type: str = "capture"
    timestamp: float
    screenshot: str  # base64 JPEG
    events: list[InputEvent] = Field(default_factory=list)
    window: WindowInfo


class SuggestionLevel(str, Enum):
    INFO = "info"
    WARNING = "warning"
    ERROR = "error"


class Suggestion(BaseModel):
    id: str
    text: str
    priority: int
    level: SuggestionLevel = SuggestionLevel.INFO


class DisplayMessage(BaseModel):
    """Python -> Rust: suggestions to display on HUD."""
    type: str = "display"
    suggestions: list[Suggestion] = Field(default_factory=list)


class PauseMessage(BaseModel):
    """Python -> Rust: pause/resume toggle."""
    type: str = "pause"
    paused: bool


class HeartbeatMessage(BaseModel):
    """Bidirectional: keepalive."""
    type: str = "heartbeat"


ServerMessageType = Union[CaptureMessage, HeartbeatMessage]
ClientMessageType = Union[DisplayMessage, PauseMessage, HeartbeatMessage]


def parse_server_message(raw: str) -> ServerMessageType:
    """Parse a message from Rust daemon. Dispatch based on `type` field."""
    data = json.loads(raw)
    msg_type = data.get("type", "")
    if msg_type == "capture":
        return CaptureMessage.model_validate(data)
    elif msg_type == "heartbeat":
        return HeartbeatMessage.model_validate(data)
    raise ValueError(f"Unknown server message type: {msg_type}")


def build_client_message(msg: ClientMessageType) -> str:
    """Serialize a message to send to Rust daemon. Returns JSON string."""
    return msg.model_dump_json()
