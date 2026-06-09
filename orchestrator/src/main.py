from __future__ import annotations

import asyncio
import hashlib
import logging
import signal
import sys
from pathlib import Path

# Allow running as both `python src/main.py` and `python -m src.main`
if __name__ == "__main__" and not __package__:
    _root = Path(__file__).resolve().parent.parent
    sys.path.insert(0, str(_root))
    __package__ = "src"

from src.config.loader import load_config, ConfigError
from src.config.validator import validate_config
from src.ipc.client import IpcClient
from src.ipc.protocol import (
    DisplayMessage,
    PauseMessage,
    CaptureMessage,
    HeartbeatMessage,
    Suggestion,
    SuggestionLevel,
    parse_server_message,
    build_client_message,
)
from src.llm.client import QwenClient
from src.scene.detector import SceneDetector
from src.engine.dedup import deduplicate_suggestions
from src.engine.priority import rank_suggestions
from src.engine.scheduler import DisplayScheduler
from src.knowledge.db import KnowledgeDB
from src.knowledge.archive import get_archiver
from src.daemon import install_systemd_unit

logger = logging.getLogger(__name__)
logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)s] %(message)s")


async def main() -> None:
    logger.info("SmarterAID orchestrator starting")

    config_path = _find_config()
    if not config_path:
        logger.error("No config file found. Create ~/.config/smarteraidd/config.toml")
        _write_default_config()
        return

    try:
        config = load_config(config_path)
    except ConfigError as e:
        logger.error(f"Config error: {e}")
        return

    errors = validate_config(config)
    if errors:
        for e in errors:
            logger.error(f"Config error: {e}")
        return

    # Handle --install-daemon flag
    if "--install-daemon" in sys.argv:
        install_systemd_unit(config_path)
        return

    # Initialize knowledge base
    db_path: str = ":memory:"
    if config.privacy.encryption:
        kb_dir = Path.home() / ".local/share/smarteraidd"
        kb_dir.mkdir(parents=True, exist_ok=True)
        db_path = str(kb_dir / "knowledge.db")

    db = KnowledgeDB(db_path=db_path, encrypt=config.privacy.encryption)
    db.initialize()

    archiver = get_archiver(db)
    llm_client = QwenClient(
        api_key=config.llm.api_key,
        api_base=config.llm.api_base,
        model=config.llm.model,
    )
    detector = SceneDetector(llm_client)
    scheduler = DisplayScheduler(
        cooldown_sec=config.general.suggestion_ttl_sec,
        max_visible=config.general.max_suggestions_visible,
    )

    client = IpcClient("/tmp/smarteraidd.sock")
    paused = False
    shutdown = asyncio.Event()
    last_screenshot_hash: str | None = None

    # SIGINT/SIGTERM: first press = graceful shutdown, second press = force
    shutdown_count = 0

    def on_signal() -> None:
        nonlocal shutdown_count
        shutdown_count += 1
        if shutdown_count >= 2:
            logger.warning("Force quitting")
            sys.exit(1)
        logger.info("Shutting down (press again to force)...")
        shutdown.set()

    loop = asyncio.get_running_loop()
    for sig in (signal.SIGINT, signal.SIGTERM):
        loop.add_signal_handler(sig, on_signal)

    # Connect to daemon
    try:
        await client.connect()
    except Exception as e:
        logger.error(f"Failed to connect to daemon: {e}")
        return

    # Select active scene
    active_scene = config.scenes[0] if config.scenes else None
    if not active_scene:
        logger.error("No scenes configured")
        return

    logger.info(f"Active scene: {active_scene.name}")
    interval = config.general.capture_interval_sec

    while not shutdown.is_set():
        try:
            raw = await asyncio.wait_for(client.receive_raw(), timeout=5.0)
            server_msg = parse_server_message(raw)
        except asyncio.TimeoutError:
            continue
        except Exception as e:
            logger.error(f"IPC receive error: {e}, attempting reconnect...")
            try:
                await client.disconnect()
            except Exception:
                pass
            await asyncio.sleep(1)
            try:
                await client.connect()
                logger.info("Reconnected to daemon")
            except Exception as reconnect_err:
                logger.error(f"Reconnect failed: {reconnect_err}, retrying...")
                await asyncio.sleep(3)
            continue

        if isinstance(server_msg, HeartbeatMessage):
            continue

        if not isinstance(server_msg, CaptureMessage):
            continue

        if paused:
            continue

        capture = server_msg

        # Idle detection: skip LLM call if screenshot unchanged
        current_hash = hashlib.md5(capture.screenshot.encode()).hexdigest()
        if last_screenshot_hash == current_hash and not capture.events:
            continue
        last_screenshot_hash = current_hash

        # Scene detection + LLM analysis
        response = await detector.detect(
            screenshot_b64=capture.screenshot,
            active_scene=active_scene,
        )

        if response.error:
            logger.error(f"LLM error: {response.error}")
            error_display = DisplayMessage(
                suggestions=[
                    Suggestion(
                        id="error",
                        text=f"LLM Error: {response.error[:80]}",
                        priority=0,
                        level=SuggestionLevel.ERROR,
                    )
                ],
            )
            try:
                await client.send(build_client_message(error_display))
            except Exception:
                pass
            continue

        if not response.is_match:
            warning_display = DisplayMessage(
                suggestions=[
                    Suggestion(
                        id="mismatch",
                        text=f"场景不匹配: {response.match_reason}。建议切换到合适的Prompt。",
                        priority=0,
                        level=SuggestionLevel.WARNING,
                    )
                ],
            )
            try:
                await client.send(build_client_message(warning_display))
            except Exception:
                pass
            continue

        # Process suggestions
        if response.suggestions:
            deduped = deduplicate_suggestions(response.suggestions)
            ranked = rank_suggestions(deduped)
            selected = scheduler.select_for_display(ranked)

            if selected:
                display_suggestions = [
                    Suggestion(
                        id=f"sug_{i}",
                        text=s,
                        priority=len(selected) - i,
                        level=SuggestionLevel.INFO,
                    )
                    for i, s in enumerate(selected)
                ]
                display_msg = DisplayMessage(suggestions=display_suggestions)
                try:
                    await client.send(build_client_message(display_msg))
                    for s in selected:
                        scheduler.record_display(s)
                except Exception as e:
                    logger.error(f"Failed to send display: {e}")

            # Archive to knowledge base
            window_title = capture.window.title if capture.window else ""
            archiver.archive_batch(
                suggestions=ranked,
                scene_tag=active_scene.name,
                window_title=window_title,
                source_prompt=active_scene.prompt,
            )

    # Graceful shutdown
    logger.info("Shutting down...")
    try:
        await client.disconnect()
    except Exception:
        pass
    db.close()
    logger.info("Goodbye")


def _find_config() -> str | None:
    paths = [
        "config.toml",
        "../config.toml",          # project root when running from orchestrator/
        "~/.config/smarteraidd/config.toml",
        "/etc/smarteraidd/config.toml",
    ]
    for p in paths:
        expanded = Path(p).expanduser()
        if expanded.exists():
            return str(expanded)
    return None


def _write_default_config() -> None:
    config_dir = Path.home() / ".config/smarteraidd"
    config_dir.mkdir(parents=True, exist_ok=True)
    config_path = config_dir / "config.toml"
    default = """[general]
capture_interval_sec = 3
hud_position = "bottom-right"
language = "zh"

[privacy]
retention_hours = 24
encryption = true
hotkey_pause = "Ctrl+Shift+P"

[llm]
provider = "qwen"
model = "qwen3.7-plus"
api_base = "https://dashscope.aliyuncs.com/compatible-mode/v1"
api_key = ""

[[scenes]]
name = "通用"
scene_description = "通用桌面场景"
prompt = "你是通用效率助手，观察用户屏幕给出简洁的效率建议"
"""
    config_path.write_text(default)
    logger.info(f"Default config written to {config_path}")
    logger.info("Edit it and set your api_key before starting")


if __name__ == "__main__":
    asyncio.run(main())
