from __future__ import annotations

import logging

from src.knowledge.db import KnowledgeDB

logger = logging.getLogger(__name__)


class Archiver:
    def __init__(self, db: KnowledgeDB):
        self.db = db

    def archive_suggestion(
        self,
        suggestion_text: str,
        scene_tag: str,
        window_title: str = "",
        context_summary: str = "",
        enriched_content: str = "",
        tags: str = "",
        source_prompt: str = "",
    ) -> None:
        sid = self.db.insert_suggestion(
            scene_tag=scene_tag,
            suggestion_text=suggestion_text,
            context_summary=context_summary,
            window_title=window_title,
            priority=0,
        )
        self.db.insert_knowledge_entry(
            suggestion_id=sid,
            enriched_content=enriched_content or suggestion_text,
            tags=tags or scene_tag,
            source_prompt=source_prompt,
        )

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


archiver: Archiver | None = None


def get_archiver(db: KnowledgeDB) -> Archiver:
    global archiver
    if archiver is None:
        archiver = Archiver(db)
    return archiver
