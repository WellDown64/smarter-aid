from __future__ import annotations


def rank_suggestions(suggestions: list[str]) -> list[str]:
    """Rank suggestions by quality heuristics: specificity, actionability, length."""

    def score(s: str) -> float:
        points = 0.0
        # Longer = more specific (up to a point)
        points += min(len(s) / 80.0, 2.0)
        # Contains keyboard shortcut
        if any(k in s for k in ("Ctrl", "Alt", "Shift", "Cmd")):
            points += 2.0
        # Contains action verb
        action_verbs = ["use", "press", "click", "type", "run", "try", "open", "install", "enable", "disable"]
        for verb in action_verbs:
            if verb.lower() in s.lower():
                points += 0.5
                break
        # Vague deterrent
        vague_words = ["maybe", "perhaps", "could", "might want"]
        for word in vague_words:
            if word.lower() in s.lower():
                points -= 1.0
                break
        return points

    scored = [(score(s), s) for s in suggestions]
    scored.sort(key=lambda x: x[0], reverse=True)
    return [s for _, s in scored]
