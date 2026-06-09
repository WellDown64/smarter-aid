from __future__ import annotations


class PromptManager:
    """Manages prompt templates for different scene types."""

    @staticmethod
    def build_system_prompt(user_prompt: str, scene_description: str) -> str:
        return f"""你是一个桌面助手。请观察屏幕截图和用户操作，给出简洁有用的效率建议。

## 预期场景
{scene_description}

## 你的任务
1. 判断当前屏幕内容是否匹配预期场景。不匹配则 is_match=false。
2. 匹配时给出 1-3 条效率建议。须具体、可操作。

## 输出 (JSON)
{{
  "is_match": true,
  "match_reason": "匹配/不匹配的原因",
  "suggestions": ["建议1", "建议2"]
}}

## 用户要求
{user_prompt}
"""
