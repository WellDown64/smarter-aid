# SmarterAID - Design Spec

## Overview

SmarterAID is an AI-powered desktop assistant that continuously reads screen content and keyboard/mouse input, uses Qwen (通义千问) vision LLM to generate productivity suggestions, and displays them as a HUD overlay on screen. Suggestions are archived into a personal knowledge base with contextual enrichment.

## Core Decisions

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Trigger mode | Continuous monitoring, auto-push | Always-on coach experience |
| LLM | Qwen 3.7-Plus (通义千问) | Vision Arena top-5, best-in-class for Chinese screenshots/GUI |
| Screen capture | Direct screenshots → Vision API | Qwen's vision capability handles screenshots directly |
| Display | HUD overlay (wlr-layer-shell) | Low-intrusion, always visible, no focus stealing |
| Scene detection | LLM-based self-check | Compares current screen against prompt's declared scene |
| Platform | Wayland (Linux) | Target compositor: wlroots-based + KDE/GNOME |
| Privacy | Encrypted local storage, time-based cleanup | SQLCipher, configurable retention |
| Knowledge base | Suggestions archived with context | Personal productivity knowledge accumulation |
| Key/mouse granularity | Fine-grained (key values captured) | Maximum context for LLM |
| Capture frequency | Fixed interval, 1-5s (configurable) | Predictable cost, near real-time |
| Tech stack | Rust daemon + Python orchestrator (IPC) | Rust for real-time capture/overlay, Python for LLM/KB |
| IPC protocol | Unix Domain Socket + JSON | Simple, debuggable, sufficient for second-level interactions |

## Architecture

```
Rust Daemon (Wayland Client)          Python Orchestrator
┌─────────────────────────┐          ┌──────────────────────┐
│ PipeWire Portal → 截屏   │  Unix   │ IPC Client            │
│ libei/evdev → 键鼠捕获   │ Socket  │ LLM Client (Qwen)     │
│ wlr-layer-shell → HUD   │◄─JSON─►│ Scene Detector        │
│ Unix Socket Server      │          │ Suggestion Engine     │
└─────────────────────────┘          │ Knowledge Base (SQLCipher)
                                     │ Config Manager (TOML)
                                     └──────────────────────┘
```

## Data Flow (per cycle, ~1-5s)

1. Rust: PipeWire screenshot → JPEG bytes; evdev collects input events → JSON
2. Rust → Unix Socket → Python: `{screenshot, events, window_info}`
3. Python: Quick filter (any screen change? any user activity?) → skip if idle
4. Python → Qwen: Scene detection (does current screen match prompt's intended scene?)
   - Mismatch → send HUD warning, continue monitoring
5. Python → Qwen: Submit (screenshot + user prompt + event context) → get suggestions
6. Suggestion Engine: dedup (similarity threshold), prioritize, schedule display
7. Python → Rust: `{display: [{text, priority}], archive: [...]}`
8. Rust: Render to HUD overlay (layer-shell)
9. Python: Archive to Knowledge Base with enriched context

## Rust Daemon Structure

```
src/
├── main.rs              # Entry, Wayland compositor connection
├── capture/
│   ├── screenshot.rs    # PipeWire portal screenshot → JPEG
│   └── input.rs         # evdev/libei key/mouse capture → JSON
├── overlay/
│   ├── layer_shell.rs   # wlr-layer-shell surface management
│   └── render.rs        # Text rendering (tiny-skia or cairo)
├── ipc/
│   └── server.rs        # Unix Domain Socket server (tokio)
└── config.rs            # Rust-side config (socket path, etc.)
```

**HUD display rules:**
- Position: bottom-right corner (configurable)
- Semi-transparent dark background, non-interactive (no focus steal)
- Max 3 suggestions visible at once, stacked, newest on top
- Auto-fade after 15s (configurable)
- User can dismiss with Escape key
- Scene mismatch warnings shown in yellow/orange

## Python Orchestrator Structure

```
src/
├── main.py               # Entry, main loop
├── ipc/client.py          # Unix Socket client
├── llm/
│   ├── client.py          # Qwen API (OpenAI-compatible)
│   └── prompts.py         # Prompt templates
├── scene/detector.py      # Scene detection + prompt matching
├── engine/
│   ├── dedup.py           # Suggestion dedup (similarity threshold)
│   ├── priority.py        # Priority ranking
│   └── scheduler.py       # Display pacing
├── knowledge/
│   ├── db.py              # SQLite + SQLCipher operations
│   ├── archive.py         # Suggestion archiving with context
│   └── export.py          # Markdown/JSON export
├── config/
│   ├── loader.py          # TOML config loader
│   └── validator.py       # Config validation
└── daemon.py              # systemd user unit management
```

## Knowledge Base Schema (SQLite)

```sql
suggestions (
    id INTEGER PRIMARY KEY,
    created_at TIMESTAMP,
    scene_tag TEXT,
    suggestion_text TEXT,
    context_summary TEXT,
    window_title TEXT,
    screenshot_thumbnail BLOB,
    priority INTEGER
)

knowledge_entries (
    id INTEGER PRIMARY KEY,
    suggestion_id INTEGER REFERENCES suggestions(id),
    enriched_content TEXT,
    tags TEXT,
    source_prompt TEXT
)
```

## Configuration (TOML)

```toml
[general]
capture_interval_sec = 3
hud_position = "bottom-right"
language = "zh"
max_suggestions_visible = 3
suggestion_ttl_sec = 15

[privacy]
retention_hours = 24
encryption = true
hotkey_pause = "Ctrl+Shift+P"

[llm]
provider = "qwen"
model = "qwen3.7-plus"
api_base = "https://dashscope.aliyuncs.com/compatible-mode/v1"

[[scenes]]
name = "编程"
scene_description = "编程开发环境，包括代码编辑器、IDE、终端等，用户在编写、调试或阅读代码"
prompt = "你是一个编程效率助手。观察用户的IDE操作，建议可用的快捷键、代码优化、重构机会..."

[[scenes]]
name = "通用"
scene_description = "通用桌面场景，包括浏览网页、处理文档、文件管理等日常操作"
prompt = "你是一个通用效率助手。观察用户当前屏幕，发现有更高效的操作方式时给出简洁建议..."
```

## Error Handling

| Fault | Scope | Strategy |
|-------|-------|----------|
| Qwen API timeout/rate-limit | Python | Exponential backoff (max 3 retries), skip cycle |
| Qwen API key invalid | Python | Red warning on HUD, enter standby |
| Python process crash | Python | Rust detects socket break → HUD "Service interrupted" → systemd restart |
| Rust daemon crash | Rust | Python detects socket break → systemd restart → reconnect |
| Screenshot permission denied | Rust | HUD setup guide ("enable xdg-desktop-portal") |
| Input permission denied | Rust | HUD guide ("add user to input group"), screenshot continues |
| Compositor no layer-shell | Rust | Fallback to plain top-level window |
| Knowledge base disk full | Python | HUD alert, auto-purge old records, pause archiving if critical |
| Scene mismatch | Python | HUD yellow warning, suggest switching prompt |

## Privacy Mode

User toggles via hotkey (Ctrl+Shift+P). Paused mode:
- Screenshot capture stops
- Key/mouse capture stops
- LLM calls stop
- Rust daemon stays alive, maintains socket heartbeat
- HUD shows "Paused" indicator

## Test Strategy

**Rust side:**
- Unit: IPC message serialization/deserialization
- Unit: Input event aggregation logic
- Integration: Simulated PipeWire screenshot pipeline
- Integration: layer-shell surface create/destroy lifecycle
- Manual: Wayland compositor compatibility matrix (KDE, GNOME, Sway, Hyprland)

**Python side:**
- Unit: Qwen API request/response parsing
- Unit: Suggestion dedup algorithm
- Unit: Scene detection logic
- Unit: Knowledge base CRUD
- Integration: IPC full send/receive cycle
- E2E: Mock screenshot → LLM → HUD display pipeline

**Core principle:** Rust and Python testable independently; IPC is the only coupling point.

## Estimated Code Size

| Component | Language | LOC |
|-----------|----------|-----|
| Wayland screenshot (PipeWire) | Rust | 300-500 |
| Key/mouse capture (evdev) | Rust | 400-600 |
| HUD overlay (layer-shell) | Rust | 500-800 |
| IPC (socket server) | Rust | 200-300 |
| **Rust subtotal** | | **1,400-2,200** |
| LLM API client (Qwen) | Python | 200-300 |
| Scene detection + prompt matching | Python | 300-400 |
| Suggestion engine (dedup/priority) | Python | 300-400 |
| Knowledge base + export | Python | 300-400 |
| Config management + encryption | Python | 200-300 |
| Main loop + daemon management | Python | 200-300 |
| **Python subtotal** | | **1,500-2,100** |
| **Total** | | **~2,900-4,300** |
