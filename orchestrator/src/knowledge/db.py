from __future__ import annotations

import sqlite3
import logging
from datetime import datetime, timedelta, timezone

logger = logging.getLogger(__name__)


SCHEMA = """
CREATE TABLE IF NOT EXISTS suggestions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    scene_tag TEXT NOT NULL,
    suggestion_text TEXT NOT NULL,
    context_summary TEXT DEFAULT '',
    window_title TEXT DEFAULT '',
    screenshot_thumbnail BLOB,
    priority INTEGER DEFAULT 0
);

CREATE TABLE IF NOT EXISTS knowledge_entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    suggestion_id INTEGER REFERENCES suggestions(id) ON DELETE CASCADE,
    enriched_content TEXT DEFAULT '',
    tags TEXT DEFAULT '',
    source_prompt TEXT DEFAULT ''
);
"""


class KnowledgeDB:
    def __init__(self, db_path: str, encrypt: bool = False):
        self.db_path = db_path
        self.encrypt = encrypt
        self.conn: sqlite3.Connection | None = None

    def initialize(self) -> None:
        if self.encrypt and self.db_path != ":memory:":
            try:
                import sqlcipher3

                self.conn = sqlcipher3.connect(self.db_path)
                self.conn.execute("PRAGMA key = 'smarteraidd'")
            except ImportError:
                logger.warning("sqlcipher3 not available, using plain SQLite")
                self.conn = sqlite3.connect(self.db_path)
        else:
            self.conn = sqlite3.connect(self.db_path)

        self.conn.executescript(SCHEMA)
        self.conn.commit()

    def insert_suggestion(
        self,
        scene_tag: str,
        suggestion_text: str,
        context_summary: str = "",
        window_title: str = "",
        screenshot_thumbnail: bytes | None = None,
        priority: int = 0,
    ) -> int:
        cursor = self.conn.execute(
            "INSERT INTO suggestions (scene_tag, suggestion_text, context_summary, window_title, screenshot_thumbnail, priority) VALUES (?, ?, ?, ?, ?, ?)",
            (scene_tag, suggestion_text, context_summary, window_title, screenshot_thumbnail, priority),
        )
        self.conn.commit()
        return cursor.lastrowid

    def insert_knowledge_entry(
        self, suggestion_id: int, enriched_content: str = "", tags: str = "", source_prompt: str = ""
    ) -> int:
        cursor = self.conn.execute(
            "INSERT INTO knowledge_entries (suggestion_id, enriched_content, tags, source_prompt) VALUES (?, ?, ?, ?)",
            (suggestion_id, enriched_content, tags, source_prompt),
        )
        self.conn.commit()
        return cursor.lastrowid

    def list_suggestions(self, limit: int = 100, offset: int = 0) -> list[tuple]:
        cursor = self.conn.execute(
            "SELECT * FROM suggestions ORDER BY created_at DESC LIMIT ? OFFSET ?",
            (limit, offset),
        )
        return cursor.fetchall()

    def cleanup(self, retention_hours: int = 24) -> int:
        # Use strftime to match SQLite CURRENT_TIMESTAMP format: "YYYY-MM-DD HH:MM:SS"
        cutoff = (datetime.now(timezone.utc) - timedelta(hours=retention_hours)).strftime(
            "%Y-%m-%d %H:%M:%S"
        )
        cursor = self.conn.execute(
            "DELETE FROM suggestions WHERE created_at < ?", (cutoff,)
        )
        self.conn.commit()
        return cursor.rowcount

    def close(self) -> None:
        if self.conn:
            self.conn.close()
