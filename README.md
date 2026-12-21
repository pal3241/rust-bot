# Sena Rust Bot

Sena is being rebuilt as a Rust-native Discord AI agent. The first milestone focuses on text chat, native LLM tool calling, SQLite memory, and contextual expressions.

## Current implementation

- Serenity Discord Gateway with mention, reply, and Sena wake-word routing.
- OpenAI-compatible provider transport for **OpenRouter** and **NVIDIA NIM**.
- Native function/tool calling with a configurable bounded multi-round loop.
- Extensible Rust `Tool` trait and registry.
- SQLite conversation history scoped per Discord user and channel.
- Owner-only durable memory: remember, recall, and forget.
- Contextual emoji expression selected from the model's emotion marker.
- Tenor GIF search and sending.
- Guild sticker discovery and native sticker sending by sticker ID.

## Requirements

- Rust stable (edition 2021)
- Discord bot token with Message Content Intent enabled
- OpenRouter or NVIDIA NIM API key
- Optional Tenor API key for GIF search

## Setup

1. Copy `.env.example` to `.env`.
2. Set `DISCORD_TOKEN`.
3. Select `LLM_PROVIDER=openrouter` or `LLM_PROVIDER=nvidia_nim` and set the matching key.
4. Set `SENA_OWNER_ID` to enable private owner memory.
5. Optionally set `TENOR_API_KEY` for GIF search.
6. Run:

```sh
cargo run
```

SQLite is stored at `data/sena.sqlite3` by default. Never commit `.env` or database files.

## Agent tools

The initial registry contains `find_gif`, `send_gif`, `list_stickers`, `use_sticker`, `remember`, `recall_memory`, and `forget_memory`. New capabilities should implement the `Tool` trait and register their JSON schema; the agent loop does not need per-tool hardcoded branches.

## Deferred

STT, Whisper, TTS, RVC, voice gateway, vision, music, scheduler, and dashboard are intentionally out of scope for now.

See [Architecture](docs/ARCHITECTURE.md) and [Roadmap](docs/ROADMAP.md).
