from __future__ import annotations

import json
from pathlib import Path


def read_markdown(file_path: str) -> str:
    """Return the raw knowledge base Markdown content."""
    path = Path(file_path)
    if not path.exists():
        return "# SmarterAID Knowledge Base\n\n(No entries yet)\n"
    return path.read_text()


def export_json(rows: list[tuple]) -> str:
    items = []
    for row in rows:
        id_, created_at, scene_tag, text, context, window, _, priority = row
        items.append({
            "id": id_,
            "created_at": created_at,
            "scene_tag": scene_tag,
            "text": text,
            "context": context,
            "window": window,
            "priority": priority,
        })
    return json.dumps(items, ensure_ascii=False, indent=2)
