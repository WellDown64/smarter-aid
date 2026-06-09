from __future__ import annotations

import asyncio
import json
import logging
from dataclasses import dataclass, field

from openai import AsyncOpenAI

logger = logging.getLogger(__name__)


@dataclass
class LLMResponse:
    suggestions: list[str] = field(default_factory=list)
    is_match: bool = True
    match_reason: str = ""
    error: str | None = None


class QwenClient:
    def __init__(self, api_key: str, api_base: str, model: str):
        self.model = model
        self.client = AsyncOpenAI(api_key=api_key, base_url=api_base)
        self.max_retries = 3
        self.retry_delay = 2.0

    async def analyze(
        self,
        screenshot_b64: str,
        prompt: str,
        scene_description: str,
    ) -> LLMResponse:
        system_prompt = _build_system_prompt(prompt, scene_description)
        messages = [
            {
                "role": "user",
                "content": [
                    {
                        "type": "image_url",
                        "image_url": {"url": f"data:image/png;base64,{screenshot_b64}"},
                    },
                    {
                        "type": "text",
                        "text": system_prompt,
                    },
                ],
            }
        ]

        for attempt in range(self.max_retries):
            try:
                response = await self.client.chat.completions.create(
                    model=self.model,
                    messages=messages,
                    max_tokens=500,
                    temperature=0.3,
                    response_format={"type": "json_object"},
                )
                content = response.choices[0].message.content
                return self._parse_response(content)

            except Exception as e:
                logger.warning(f"Qwen API error (attempt {attempt + 1}): {e}")
                if attempt < self.max_retries - 1:
                    await asyncio.sleep(self.retry_delay * (2 ** attempt))
                else:
                    return LLMResponse(error=str(e))

        return LLMResponse(error="Max retries exceeded")

    def _parse_response(self, content: str | None) -> LLMResponse:
        if not content:
            return LLMResponse(error="Empty response")

        try:
            data = json.loads(content)
        except json.JSONDecodeError as e:
            return LLMResponse(error=f"JSON parse error: {e}")

        return LLMResponse(
            suggestions=data.get("suggestions", []),
            is_match=data.get("is_match", True),
            match_reason=data.get("match_reason", ""),
        )


def _build_system_prompt(user_prompt: str, scene_description: str) -> str:
    return f"""你是一个桌面助手。请观察屏幕截图和用户操作，给出简洁有用的效率建议。

## 预期场景
{scene_description}

## 你的任务
1. 判断当前屏幕内容是否匹配上述预期场景。如果不匹配，设置 is_match=false 并说明原因。
2. 如果匹配，给出 1-3 条提高效率的建议。每条建议约100字，包含具体的快捷键、命令或操作步骤，说明这样做的好处。

## 输出格式 (JSON)
{{
  "is_match": true/false,
  "match_reason": "场景匹配/不匹配的原因",
  "suggestions": ["建议1", "建议2", "建议3"]
}}

## 用户Prompt
{user_prompt}
"""
