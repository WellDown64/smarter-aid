import tempfile
from pathlib import Path
from src.knowledge.db import KnowledgeDB
from src.knowledge.archive import Archiver
from src.knowledge.export import read_markdown, export_json


def _temp_db():
    return KnowledgeDB(Path(tempfile.mkdtemp()) / "knowledge.md")


def test_db_create_and_insert():
    db = _temp_db()
    db.initialize()

    db.insert_suggestion(
        scene_tag="编程",
        suggestion_text="Use Ctrl+D to duplicate line",
        context_summary="User was editing code in VS Code",
        window_title="VS Code",
        priority=1,
    )

    rows = db.list_suggestions(limit=10)
    assert len(rows) == 1
    assert rows[0][2] == "编程"
    assert "Ctrl+D" in rows[0][3]


def test_db_cleanup_old_records():
    db = _temp_db()
    db.initialize()

    # Insert an old entry by writing directly to the markdown file
    old_entry = """## [test] old suggestion
- **Time:** 2020-01-01 00:00:00
- **Window:** test
- **Context:**
- **Priority:** 0
"""
    content = db.file_path.read_text()
    db.file_path.write_text(content + "\n---\n" + old_entry)

    removed = db.cleanup(retention_hours=24)
    assert removed == 1
    rows = db.list_suggestions()
    assert len(rows) == 0


def test_archiver_creates_suggestion():
    db = _temp_db()
    db.initialize()
    archiver = Archiver(db)

    archiver.archive_suggestion(
        suggestion_text="Use Ctrl+Shift+P",
        scene_tag="编程",
        window_title="VS Code",
    )

    rows = db.list_suggestions()
    assert len(rows) == 1
    assert rows[0][3] == "Use Ctrl+Shift+P"


def test_archiver_batch():
    db = _temp_db()
    db.initialize()
    archiver = Archiver(db)

    archiver.archive_batch(
        suggestions=["Tip 1", "Tip 2", "Tip 3"],
        scene_tag="通用",
        window_title="Chrome",
    )

    rows = db.list_suggestions()
    assert len(rows) == 3


def test_read_markdown():
    db = _temp_db()
    db.initialize()
    db.insert_suggestion(scene_tag="编程", suggestion_text="Use Ctrl+D")
    md = read_markdown(str(db.file_path))
    assert "# SmarterAID Knowledge Base" in md
    assert "Use Ctrl+D" in md


def test_export_json():
    rows = [
        (1, "2024-06-09 10:00:00", "编程", "Use Ctrl+D", "VS Code context", "VS Code", None, 1),
    ]
    js = export_json(rows)
    assert "Use Ctrl+D" in js


def test_markdown_file_is_human_readable():
    db = _temp_db()
    db.initialize()
    db.insert_suggestion(scene_tag="编程", suggestion_text="Use Ctrl+S")
    content = db.file_path.read_text()
    # The file should be directly readable
    assert "Use Ctrl+S" in content
    assert "## [编程]" in content
