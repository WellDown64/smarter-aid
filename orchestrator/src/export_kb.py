#!/usr/bin/env python3
"""View or copy the SmarterAID knowledge base (stored as Markdown)."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

# Allow running as both `python src/export_kb.py` and `python -m src.export_kb`
if __name__ == "__main__" and not __package__:
    _root = Path(__file__).resolve().parent.parent
    sys.path.insert(0, str(_root))
    __package__ = "src"

from src.knowledge.db import KnowledgeDB
from src.knowledge.export import read_markdown, export_json


def main() -> None:
    parser = argparse.ArgumentParser(
        description="View SmarterAID knowledge base"
    )
    parser.add_argument(
        "--file",
        default="~/.local/share/smarteraidd/knowledge.md",
        help="Path to knowledge file (default: ~/.local/share/smarteraidd/knowledge.md)",
    )
    parser.add_argument(
        "--format",
        choices=["markdown", "json"],
        default="markdown",
        help="Output format (default: markdown)",
    )
    parser.add_argument(
        "--output", "-o",
        help="Copy to file (default: print to stdout)",
    )
    parser.add_argument(
        "--limit",
        type=int,
        default=500,
        help="Max entries to show (default: 500)",
    )
    parser.add_argument(
        "--scene",
        help="Filter by scene tag (e.g. '编程', '通用')",
    )
    args = parser.parse_args()

    file_path = Path(args.file).expanduser()

    if args.format == "markdown":
        output = read_markdown(str(file_path))
    else:
        db = KnowledgeDB(str(file_path))
        db.initialize()
        rows = db.list_suggestions(limit=args.limit)
        if args.scene:
            rows = [r for r in rows if r[2] == args.scene]
        output = export_json(rows)

    if args.output:
        Path(args.output).write_text(output)
        print(f"Saved to {args.output}")
    else:
        print(output)


if __name__ == "__main__":
    main()
