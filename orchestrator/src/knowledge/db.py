from __future__ import annotations

import logging
import re
from datetime import datetime, timedelta, timezone
from pathlib import Path

logger = logging.getLogger(__name__)

_SEPARATOR = "\n---\n"


class KnowledgeDB:
    def __init__(self, file_path: str):
        self.file_path = Path(file_path)

    def initialize(self) -> None:
        self.file_path.parent.mkdir(parents=True, exist_ok=True)
        if not self.file_path.exists():
            self.file_path.write_text("# SmarterAID Knowledge Base\n\n")

    def insert_suggestion(
        self,
        scene_tag: str,
        suggestion_text: str,
        context_summary: str = "",
        window_title: str = "",
        screenshot_thumbnail: bytes | None = None,
        priority: int = 0,
    ) -> int:
        now = datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M:%S")
        entry = f"""## [{scene_tag}] {_escape(suggestion_text)}
- **Time:** {now}
- **Window:** {window_title}
- **Context:** {context_summary}
- **Priority:** {priority}
"""
        with open(self.file_path, "a") as f:
            f.write(_SEPARATOR + entry)
        return 0  # id not meaningful with markdown

    def insert_knowledge_entry(
        self, suggestion_id: int, enriched_content: str = "", tags: str = "", source_prompt: str = ""
    ) -> int:
        # Append source prompt to the last entry
        if source_prompt:
            content = self.file_path.read_text()
            content = content.rstrip() + f"\n- **Source:** {source_prompt}\n"
            self.file_path.write_text(content)
        return 0

    def list_suggestions(self, limit: int = 100, offset: int = 0) -> list[tuple]:
        entries = self._parse_entries()
        entries.reverse()  # newest first
        result = []
        for i, e in enumerate(entries[offset:offset + limit]):
            result.append((
                i + 1,                     # id
                e["time"],                 # created_at
                e["scene"],                # scene_tag
                e["text"],                 # suggestion_text
                e.get("context", ""),      # context_summary
                e.get("window", ""),       # window_title
                None,                      # screenshot_thumbnail
                e.get("priority", 0),      # priority
            ))
        return result

    def cleanup(self, retention_hours: int = 24) -> int:
        cutoff = datetime.now(timezone.utc) - timedelta(hours=retention_hours)
        entries = self._parse_entries()
        kept = []
        removed = 0
        for e in entries:
            try:
                t = datetime.strptime(e["time"], "%Y-%m-%d %H:%M:%S").replace(tzinfo=timezone.utc)
            except ValueError:
                kept.append(e)
                continue
            if t >= cutoff:
                kept.append(e)
            else:
                removed += 1
        self._write_entries(kept)
        return removed

    def close(self) -> None:
        pass

    # --- internals ---

    def _parse_entries(self) -> list[dict]:
        if not self.file_path.exists():
            return []
        text = self.file_path.read_text()
        # Split on separator, skip header
        parts = text.split(_SEPARATOR)
        entries = []
        for part in parts:
            part = part.strip()
            if not part or part.startswith("# SmarterAID"):
                continue
            entry = self._parse_one(part)
            if entry:
                entries.append(entry)
        return entries

    def _parse_one(self, block: str) -> dict | None:
        # ## [scene] text
        m = re.match(r"##\s*\[([^\]]+)\]\s*(.+)", block)
        if not m:
            return None
        scene = m.group(1).strip()
        title = _unescape(m.group(2).strip())

        entry: dict = {"scene": scene, "text": title}
        for line in block.split("\n"):
            line = line.strip()
            if line.startswith("- **Time:**"):
                entry["time"] = line[len("- **Time:**"):].strip()
            elif line.startswith("- **Window:**"):
                entry["window"] = line[len("- **Window:**"):].strip()
            elif line.startswith("- **Context:**"):
                entry["context"] = line[len("- **Context:**"):].strip()
            elif line.startswith("- **Priority:**"):
                try:
                    entry["priority"] = int(line[len("- **Priority:**"):].strip())
                except ValueError:
                    pass
            elif line.startswith("- **Source:**"):
                entry["source"] = line[len("- **Source:**"):].strip()
        return entry

    def _write_entries(self, entries: list[dict]) -> None:
        lines = ["# SmarterAID Knowledge Base\n"]
        for e in entries:
            entry = f"""## [{e['scene']}] {_escape(e['text'])}
- **Time:** {e.get('time', '')}
- **Window:** {e.get('window', '')}
- **Context:** {e.get('context', '')}
- **Priority:** {e.get('priority', 0)}
"""
            if e.get("source"):
                entry += f"- **Source:** {e['source']}\n"
            lines.append(entry)
        self.file_path.write_text(_SEPARATOR.join(lines) + "\n")


def _escape(text: str) -> str:
    # Prevent markdown headings and separators in suggestion text
    return text.replace("\n", " ").replace("---", "—")


def _unescape(text: str) -> str:
    return text.replace("—", "---")
