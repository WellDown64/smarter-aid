from __future__ import annotations


def deduplicate_suggestions(
    suggestions: list[str],
    threshold: float = 0.7,
) -> list[str]:
    if not suggestions:
        return []

    result: list[str] = []
    for s in suggestions:
        is_dup = False
        for i, existing in enumerate(result):
            if _similarity(s, existing) > threshold:
                # Keep the longer one
                if len(s) > len(existing):
                    result[i] = s
                is_dup = True
                break
        if not is_dup:
            result.append(s)

    return result


def _similarity(a: str, b: str) -> float:
    """Jaccard similarity on character trigrams."""
    if len(a) < 3 or len(b) < 3:
        return 0.0
    a_tri = set(a[i:i+3] for i in range(len(a) - 2))
    b_tri = set(b[i:i+3] for i in range(len(b) - 2))
    if not a_tri or not b_tri:
        return 0.0
    intersection = a_tri & b_tri
    union = a_tri | b_tri
    return len(intersection) / len(union)
