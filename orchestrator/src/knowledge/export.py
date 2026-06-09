from __future__ import annotations


def export_markdown(rows: list[tuple]) -> str:
    import datetime as dt

    lines = [
        "# SmarterAID Knowledge Base",
        f"Exported at: {dt.datetime.now().isoformat()}",
        "",
    ]

    for row in rows:
        id_, created_at, scene_tag, text, context, window, _, priority = row
        lines.append(f"## [{scene_tag}] {text}")
        lines.append(f"- **Time:** {created_at}")
        lines.append(f"- **Window:** {window}")
        lines.append(f"- **Context:** {context}")
        lines.append(f"- **Priority:** {priority}")
        lines.append("")

    return "\n".join(lines)


def export_json(rows: list[tuple]) -> str:
    import json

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
