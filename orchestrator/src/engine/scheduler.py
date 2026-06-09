from __future__ import annotations

import time
from collections import deque


class DisplayScheduler:
    def __init__(self, cooldown_sec: float = 10.0, max_visible: int = 3):
        self.cooldown_sec = cooldown_sec
        self.max_visible = max_visible
        self._last_displayed: dict[str, float] = {}
        self._history: deque[str] = deque(maxlen=50)

    def should_display(self, suggestion_text: str) -> bool:
        key = self._text_key(suggestion_text)
        now = time.monotonic()
        last = self._last_displayed.get(key, 0)
        return now - last >= self.cooldown_sec

    def record_display(self, text: str) -> None:
        key = self._text_key(text)
        self._last_displayed[key] = time.monotonic()
        self._history.append(key)

    def select_for_display(self, suggestions: list[str]) -> list[str]:
        candidates = [s for s in suggestions if self.should_display(s)]
        return candidates[:self.max_visible]

    @staticmethod
    def _text_key(text: str) -> str:
        import hashlib
        return hashlib.md5(text.encode()).hexdigest()[:12]
