from src.knowledge.db import KnowledgeDB
from src.knowledge.archive import Archiver
from src.knowledge.export import export_markdown


def test_db_create_and_insert():
    db = KnowledgeDB(":memory:", encrypt=False)
    db.initialize()

    sid = db.insert_suggestion(
        scene_tag="编程",
        suggestion_text="Use Ctrl+D to duplicate line",
        context_summary="User was editing code in VS Code",
        window_title="VS Code",
        priority=1,
    )

    rows = db.list_suggestions(limit=10)
    assert len(rows) == 1
    assert rows[0][2] == "编程"  # scene_tag
    assert "Ctrl+D" in rows[0][3]  # suggestion_text


def test_db_cleanup_old_records():
    db = KnowledgeDB(":memory:", encrypt=False)
    db.initialize()

    db.conn.execute(
        "INSERT INTO suggestions (created_at, scene_tag, suggestion_text) VALUES (?, ?, ?)",
        ("2020-01-01 00:00:00", "test", "old suggestion"),
    )
    db.conn.commit()

    db.cleanup(retention_hours=24)
    rows = db.list_suggestions()
    assert len(rows) == 0  # old record cleaned up


def test_archiver_creates_suggestion_and_entry():
    db = KnowledgeDB(":memory:", encrypt=False)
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
    db = KnowledgeDB(":memory:", encrypt=False)
    db.initialize()
    archiver = Archiver(db)

    archiver.archive_batch(
        suggestions=["Tip 1", "Tip 2", "Tip 3"],
        scene_tag="通用",
        window_title="Chrome",
    )

    rows = db.list_suggestions()
    assert len(rows) == 3


def test_export_markdown():
    rows = [
        (1, "2024-06-09 10:00:00", "编程", "Use Ctrl+D", "VS Code context", "VS Code", None, 1),
        (2, "2024-06-09 10:05:00", "通用", "Enable dark mode", "Browser context", "Chrome", None, 2),
    ]
    md = export_markdown(rows)
    assert "# SmarterAID Knowledge Base" in md
    assert "Use Ctrl+D" in md
    assert "Enable dark mode" in md
