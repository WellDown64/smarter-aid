from src.engine.dedup import deduplicate_suggestions
from src.engine.priority import rank_suggestions


def test_deduplicate_removes_similar():
    suggestions = [
        "Use Ctrl+S to save the file",
        "Use Ctrl+S to save a file",  # similar (only "the" vs "a" differs)
        "Consider using git commit -m",
    ]
    result = deduplicate_suggestions(suggestions, threshold=0.7)
    assert len(result) == 2


def test_deduplicate_empty():
    assert deduplicate_suggestions([], threshold=0.7) == []


def test_deduplicate_all_unique():
    suggestions = ["Save often", "Close tabs", "Use search"]
    result = deduplicate_suggestions(suggestions, threshold=0.7)
    assert len(result) == 3


def test_rank_sorts_by_quality():
    suggestions = [
        "ok",  # short = lower quality
        "Use Ctrl+Shift+P to open the command palette",  # specific = higher
        "maybe try something",  # vague = lower
    ]
    ranked = rank_suggestions(suggestions)
    assert ranked[0] == "Use Ctrl+Shift+P to open the command palette"


def test_rank_rewards_shortcuts():
    suggestions = ["Try searching", "Press Ctrl+F to search"]
    ranked = rank_suggestions(suggestions)
    assert ranked[0] == "Press Ctrl+F to search"


def test_scheduler_cooldown():
    from src.engine.scheduler import DisplayScheduler
    scheduler = DisplayScheduler(cooldown_sec=60.0, max_visible=3)
    suggestions = ["Tip 1", "Tip 2"]
    selected = scheduler.select_for_display(suggestions)
    assert len(selected) == 2
    for s in selected:
        scheduler.record_display(s)
    # Same tips should be suppressed
    selected2 = scheduler.select_for_display(suggestions)
    assert len(selected2) == 0


def test_scheduler_max_visible():
    from src.engine.scheduler import DisplayScheduler
    scheduler = DisplayScheduler(cooldown_sec=0.0, max_visible=2)
    suggestions = ["Tip 1", "Tip 2", "Tip 3", "Tip 4"]
    selected = scheduler.select_for_display(suggestions)
    assert len(selected) <= 2
