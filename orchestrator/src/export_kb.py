#!/usr/bin/env python3
"""Export SmarterAID knowledge base to Markdown or JSON."""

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
from src.knowledge.export import export_markdown, export_json


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Export SmarterAID knowledge base"
    )
    parser.add_argument(
        "--db",
        default="~/.local/share/smarteraidd/knowledge.db",
        help="Path to knowledge database (default: ~/.local/share/smarteraidd/knowledge.db)",
    )
    parser.add_argument(
        "--format",
        choices=["markdown", "json"],
        default="markdown",
        help="Export format (default: markdown)",
    )
    parser.add_argument(
        "--output", "-o",
        help="Output file path (default: stdout)",
    )
    parser.add_argument(
        "--limit",
        type=int,
        default=500,
        help="Max rows to export (default: 500)",
    )
    parser.add_argument(
        "--scene",
        help="Filter by scene tag (e.g. '编程', '通用')",
    )
    args = parser.parse_args()

    db_path = Path(args.db).expanduser()

    if not db_path.exists():
        print(f"Database not found: {db_path}", file=sys.stderr)
        print("Run the orchestrator first to generate suggestions.", file=sys.stderr)
        sys.exit(1)

    # Try with encryption first, fall back to plaintext
    db = KnowledgeDB(str(db_path), encrypt=True)
    try:
        db.initialize()
    except Exception:
        print("Failed to open encrypted database. Is sqlcipher3 installed?",
              file=sys.stderr)
        print("Try: pip install sqlcipher3", file=sys.stderr)
        print("Or if using plain SQLite: python src/export_kb.py --db :memory:",
              file=sys.stderr)
        sys.exit(1)

    rows = db.list_suggestions(limit=args.limit)

    if args.scene:
        rows = [r for r in rows if r[2] == args.scene]

    if args.format == "markdown":
        output = export_markdown(rows)
    else:
        output = export_json(rows)

    if args.output:
        Path(args.output).write_text(output)
        print(f"Exported {len(rows)} entries to {args.output}")
    else:
        print(output)

    db.close()


if __name__ == "__main__":
    main()
