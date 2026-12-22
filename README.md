# Sena Rust Bot

Sena is being rebuilt as a Rust-native Discord AI agent. The first milestone focuses on text chat, native LLM tool calling, SQLite memory, and contextual expressions.

## Current implementation

- Serenity Discord Gateway with mention, reply, and Sena wake-word routing.
- OpenAI-compatible provider transport for **OpenRouter** and **NVIDIA NIM**.
- Native function/tool calling with a configurable bounded multi-round loop.
- Extensible Rust `Tool` trait and registry.
- SQLite conversation history scoped per Discord user and channel.
- Owner-only durable memory: remember, recall, and forget.
- SQLite WAL storage with bounded conversation history and soft-deleted owner memories.
- Catalog-scored emoji expression selected through the use_emoji tool.
- KLIPY GIF search and sending, with Search KLIPY attribution.
- Guild sticker discovery and native sticker sending by sticker ID, with channel and per-asset cooldowns.\n- Asia/Jakarta time and message reaction tools.\n- Per-channel sessions: 10-minute inactivity timeout, `sena stop`, and `sena quiet` / `sena quiet off`.

## Requirements

- Rust stable (edition 2021)
- Discord bot token with Message Content Intent enabled
- OpenRouter or NVIDIA NIM API key
- Optional KLIPY API key for GIF search
- A writable, persistent directory for the SQLite database

## Setup

1. Copy `.env.example` to `.env`.
2. Set `DISCORD_TOKEN`.
3. Select `LLM_PROVIDER=openrouter` or `LLM_PROVIDER=nvidia_nim` and set the matching key.
4. Set `SENA_OWNER_ID` to enable private owner memory.
5. Optionally set `KLIPY_API_KEY` for GIF search.
6. Run:

```sh
cargo run
```

Memory is stored at `data/sena.sqlite` by default. The database is created automatically on first launch. If your existing `.env` still sets `MEMORY_FILE=data/sena.json`, change it to `MEMORY_FILE=data/sena.sqlite` before starting this version; the old JSON file is left untouched. Never commit `.env` or runtime data files. On a VPS, ensure the `data/` directory is on persistent storage and included in backups.

KLIPY test keys are limited to 100 API requests per hour. Create a key in the [KLIPY Partner Panel](https://partner.klipy.com/). KLIPY requires attribution. Note that its integration policy says custom server-side requests require prior approval; confirm that a Discord bot backend is permitted with KLIPY before production use.\n\n## Storage notes

SQLite is embedded and requires no hosted database. WAL mode is enabled. Conversation history is capped at 100 stored messages per channel/user pair and 12 messages are loaded into each prompt. Owner memories are private and forgetting them soft-deletes matching records. Keep the database private and back it up.

## Agent tools

The registry contains `find_gif`, `send_gif`, `list_stickers`, `use_sticker`, `remember`, `recall_memory`, `forget_memory`, `get_time`, `react_message`, and `use_emoji`. New capabilities should implement the `Tool` trait and register their JSON schema; the agent loop does not need per-tool hardcoded branches.

## Deferred

STT, Whisper, TTS, RVC, voice gateway, vision, music, scheduler, and dashboard are intentionally out of scope for now.

See [Architecture](docs/ARCHITECTURE.md) and [Roadmap](docs/ROADMAP.md).


## Math tool

Sena exposes a deterministic `math` tool for numerical work. Examples:

- `math("(125 * 48) / 6")` → `1000`
- `math("sqrt(144)")` → `12`
- `math("percent(250, 15)")` → `37.5`
- `math("sin_deg(30)")` → `0.5`
- `math("factorial(10)")` → `3628800`

The evaluator accepts arithmetic, parentheses, powers (`^`), constants (`pi`, `e`, `tau`), common trigonometric and numeric functions, and the custom helpers `sin_deg`, `cos_deg`, `tan_deg`, `percent`, `factorial`, `min2`, and `max2`. Standard trigonometric functions use radians; the `_deg` variants use degrees. Expressions are limited to 512 characters, evaluated by a parser (not `eval`), and non-finite results are rejected. See [Math Engine](docs/MATH_ENGINE.md) for the supported syntax and limitations.
