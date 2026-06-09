from __future__ import annotations

import logging

from src.knowledge.db import KnowledgeDB

logger = logging.getLogger(__name__)


class Archiver:
    def __init__(self, store: KnowledgeDB):
        self.store = store

    def archive_suggestion(
        self,
        suggestion_text: str,
        scene_tag: str,
        window_title: str = "",
        context_summary: str = "",
        source_prompt: str = "",
    ) -> None:
        sid = self.store.insert_suggestion(
            scene_tag=scene_tag,
            suggestion_text=suggestion_text,
            context_summary=context_summary,
            window_title=window_title,
        )
        if source_prompt:
            self.store.insert_knowledge_entry(sid, source_prompt=source_prompt)

    def archive_batch(
        self,
        suggestions: list[str],
        scene_tag: str,
        window_title: str = "",
        context_summary: str = "",
        source_prompt: str = "",
    ) -> None:
        for s in suggestions:
            self.archive_suggestion(
                suggestion_text=s,
                scene_tag=scene_tag,
                window_title=window_title,
                context_summary=context_summary,
                source_prompt=source_prompt,
            )


_store: KnowledgeDB | None = None


def get_archiver(store: KnowledgeDB) -> Archiver:
    global _store
    if _store is None:
        _store = store
    return Archiver(_store)
