# Sena Rust Bot

A Rust-first Discord AI agent. The initial scope is text chat, native LLM tool calling, SQLite memory, and contextual expressions. Voice/STT/Whisper/RVC are intentionally out of scope for now.

## Status

Foundation implementation is being built in small, verifiable stages. See `docs/ARCHITECTURE.md` and `docs/ROADMAP.md`.

## Requirements

- Rust stable (edition 2021)
- A Discord bot token with Message Content Intent enabled
- An OpenRouter or NVIDIA NIM API key

## Configuration

Copy `.env.example` to `.env` and configure `DISCORD_TOKEN`, `LLM_PROVIDER`, and the matching provider API key. Never commit `.env`.

## Run

```sh
cargo run
```

SQLite data is stored under `data/sena.sqlite3` by default.

## Scope boundaries

The first milestone contains Discord text chat, an OpenAI-compatible provider abstraction for OpenRouter and NVIDIA NIM, a bounded tool-call loop, a registry-based tool system, private/user-scoped SQLite memory, and emoji expressions. No STT, Whisper, TTS, RVC, or voice gateway dependencies are included.
